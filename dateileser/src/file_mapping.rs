// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! io/FileMapping.cpp (POSIX): Lesepfad. Das Original bildet die Datei per mmap ab; hier wird die Datei geöffnet,
//! die Größe geprüft (leer, über 1 GiB) und der Inhalt auf Anfrage gelesen (pread, ohne unsafe).
//! Nicht-reguläre Dateien (z. B. Verzeichnisse) scheitern im Original erst in mmap (ENODEV); das wird hier mit
//! demselben errno nachgebildet.

use std::fs::File;
use std::os::unix::fs::FileExt;
use std::os::unix::fs::MetadataExt;

use crate::file_io::{errno_of, lossy, path_of, FileError};

const ENODEV: i32 = 19;

pub struct FileMapping {
    file: File,
    size: usize,
}

impl FileMapping {
    pub fn new(path: &[u8]) -> Result<FileMapping, FileError> {
        let file = File::open(path_of(path))
            .map_err(|e| FileError::Errno { code: errno_of(&e), msg: format!("Failed to open '{}'", lossy(path)) })?;
        let m = file.metadata().map_err(|e| FileError::Errno { code: errno_of(&e), msg: format!("Failed to stat {}", lossy(path)) })?;
        /* mapping empty files can't be useful, let's make this a failure */
        if m.size() == 0 {
            return Err(FileError::Runtime(format!("File empty: {}", lossy(path))));
        }
        /* file is too large */
        if m.size() > 1024 * 1024 * 1024 {
            return Err(FileError::Runtime(format!("File too large: {}", lossy(path))));
        }
        if !m.is_file() {
            return Err(FileError::Errno { code: ENODEV, msg: format!("Failed to map {}", lossy(path)) });
        }
        Ok(FileMapping { file, size: m.size() as usize })
    }

    pub fn size(&self) -> usize {
        self.size
    }

    /// Bytes ab `offset` (höchstens `len`), wie ein Ausschnitt der Abbildung.
    pub fn read_at(&self, offset: usize, len: usize) -> Vec<u8> {
        let end = (offset + len).min(self.size);
        if offset >= end {
            return Vec::new();
        }
        let mut buf = vec![0u8; end - offset];
        let mut got = 0;
        while got < buf.len() {
            match self.file.read_at(&mut buf[got..], (offset + got) as u64) {
                Ok(0) | Err(_) => break,
                Ok(n) => got += n,
            }
        }
        buf.truncate(got);
        buf
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::ffi::OsStrExt;

    #[test]
    fn lesen_grenzen() {
        let d = std::env::temp_dir().join(format!("k22_fm_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("datei");
        std::fs::write(&p, b"abcdef").unwrap();
        let m = FileMapping::new(p.as_os_str().as_bytes()).unwrap();
        assert_eq!(m.read_at(2, 3), b"cde");
        assert!(m.read_at(6, 1).is_empty()); // ab Dateiende
        assert!(m.read_at(100, 5).is_empty());
        // Datei nach dem Abbilden gekuerzt: read liefert 0 Byte -> Abbruch der Schleife, leeres Ergebnis
        std::fs::File::options().write(true).open(&p).unwrap().set_len(0).unwrap();
        assert!(m.read_at(0, 6).is_empty());
        let _ = std::fs::remove_dir_all(&d);
    }
}
