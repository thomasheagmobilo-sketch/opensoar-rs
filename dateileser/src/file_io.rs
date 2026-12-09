// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! io/FileOutputStream.cxx (POSIX-Zweig, Modus CREATE ohne O_TMPFILE: Android nutzt es nicht),
//! system/FileUtil.hpp (`File::Delete`, `File::Replace`), `Directory::Create` und die Fehlerart
//! `std::system_error`/`std::runtime_error` mit dem Text, den `what()` liefert.
//! Pfade sind Bytes (wie überall im Port).

use std::ffi::OsStr;
use std::fs::OpenOptions;
use std::io::Write;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

/// Ausnahme der Originalquellen: `std::system_error` (errno) oder `std::runtime_error`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileError {
    /// `FmtErrno(code, fmt, ...)`: Meldung ohne den Zusatz ": strerror"
    Errno { code: i32, msg: String },
    /// `std::runtime_error`
    Runtime(String),
}

impl FileError {
    /// `what()`: bei system_error "Meldung: strerror(code)", bei runtime_error die Meldung.
    pub fn what(&self) -> String {
        match self {
            FileError::Errno { code, msg } => format!("{}: {}", msg, strerror(*code)),
            FileError::Runtime(m) => m.clone(),
        }
    }
}

/// strerror(code) ohne Rusts Zusatz " (os error N)".
pub fn strerror(code: i32) -> String {
    let mut s = std::io::Error::from_raw_os_error(code).to_string();
    let p = s.rfind(" (os error ").unwrap_or(s.len());
    s.truncate(p);
    s
}

pub fn errno_of(e: &std::io::Error) -> i32 {
    e.raw_os_error().unwrap_or(0)
}

pub fn path_of(b: &[u8]) -> &Path {
    Path::new(OsStr::from_bytes(b))
}

pub fn lossy(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

/// `File::Delete(path)`: unlink, Fehler werden ignoriert (Rückgabe = Erfolg).
pub fn delete(path: &[u8]) -> bool {
    std::fs::remove_file(path_of(path)).is_ok()
}

/// `File::Replace(old, new)`: rename(2).
pub fn replace(old: &[u8], new: &[u8]) -> Result<(), i32> {
    std::fs::rename(path_of(old), path_of(new)).map_err(|e| errno_of(&e))
}

/// `Directory::Create(path)`: mkdir(path, 0777), Fehler (auch "existiert schon") werden ignoriert.
pub fn directory_create(path: &[u8]) {
    use std::os::unix::fs::DirBuilderExt;
    let _ = std::fs::DirBuilder::new().mode(0o777).create(path_of(path));
}

/// `FileOutputStream(path)` im Modus CREATE: schreibt in `path.tmp`, `commit` benennt um.
pub struct FileOutputStream {
    file: Option<std::fs::File>,
    path: Vec<u8>,
    tmp_path: Option<Vec<u8>>,
}

impl FileOutputStream {
    pub fn create(path: &[u8]) -> Result<Self, FileError> {
        let mut tmp = path.to_vec();
        tmp.extend_from_slice(b".tmp");
        delete(&tmp);
        if let Ok(f) = OpenOptions::new().write(true).create_new(true).mode(0o666).open(path_of(&tmp)) {
            return Ok(FileOutputStream { file: Some(f), path: path.to_vec(), tmp_path: Some(tmp) });
        }
        // Rückfall auf gewöhnliches POSIX: O_WRONLY|O_CREAT|O_TRUNC
        match OpenOptions::new().write(true).create(true).truncate(true).mode(0o666).open(path_of(path)) {
            // Wie im Original bleibt tmp_path auch im Rückfall gesetzt (Commit benennt dann die fehlende .tmp um -> Fehler)
            Ok(f) => Ok(FileOutputStream { file: Some(f), path: path.to_vec(), tmp_path: Some(tmp) }),
            Err(e) => Err(FileError::Errno { code: errno_of(&e), msg: format!("Failed to create {}", lossy(path)) }),
        }
    }

    pub fn write(&mut self, src: &[u8]) -> Result<(), FileError> {
        let f = self.file.as_mut().expect("Datei offen");
        // wie fd.Write(): genau ein write(2); kurzes Schreiben gilt als ENOSPC
        match f.write(src) {
            Ok(n) if n >= src.len() => Ok(()),
            Ok(_) => Err(FileError::Errno { code: 28, msg: format!("Failed to write to {}", lossy(&self.path)) }),
            Err(e) => Err(FileError::Errno { code: errno_of(&e).max(1), msg: format!("Failed to write to {}", lossy(&self.path)) }),
        }
    }

    /// `Commit()`: schließen, dann `tmp_path` über `path` umbenennen; bei Fehler `tmp_path` löschen.
    pub fn commit(mut self) -> Result<(), FileError> {
        self.file = None; // Close()
        if let Some(tmp) = self.tmp_path.clone()
            && let Err(code) = replace(&tmp, &self.path)
        {
            delete(&tmp);
            return Err(FileError::Errno { code, msg: "Failed to rename file".to_string() });
        }
        Ok(())
    }
}

impl Drop for FileOutputStream {
    /// `~FileOutputStream()` ruft `Cancel()`, solange nicht committet wurde.
    fn drop(&mut self) {
        if self.file.is_none() {
            return;
        }
        self.file = None;
        match &self.tmp_path {
            Some(tmp) => {
                delete(tmp);
            }
            None => {
                delete(&self.path);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmpdir(n: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("k22_fio_{}_{}", n, std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn strerror_ohne_zusatz() {
        assert_eq!(strerror(2), "No such file or directory");
        assert!(!strerror(99999).contains("os error"));
    }

    /// Ohne tmp_path (nur durch direkten Aufbau erreichbar): commit tut nichts, Drop loescht das Ziel selbst.
    #[test]
    fn ohne_tmp_pfad() {
        let d = tmpdir("ohne_tmp");
        let p = d.join("ziel");
        let pb = p.as_os_str().as_bytes().to_vec();
        let f = std::fs::File::create(&p).unwrap();
        let os = FileOutputStream { file: Some(f), path: pb.clone(), tmp_path: None };
        assert!(os.commit().is_ok());
        assert!(p.exists());
        let f = std::fs::File::create(&p).unwrap();
        drop(FileOutputStream { file: Some(f), path: pb, tmp_path: None });
        assert!(!p.exists());
        let _ = std::fs::remove_dir_all(&d);
    }
}
