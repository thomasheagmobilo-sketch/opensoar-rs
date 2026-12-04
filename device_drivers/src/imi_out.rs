//! Ausgabestrom fuer IMI-IGC: FileOutputStream + BufferedOutputStream des Originals
//! (io/FileOutputStream.cxx ohne O_TMPFILE wie im Android-Bau, io/BufferedOutputStream.cxx, Puffer 32768).
//! Ohne Senke (`Os::new()`) sammelt `Os` alles im Speicher (fuer Pruefstuecke und Kopfzeilen-Tests).

use std::ffi::OsStr;
use std::fs;
use std::io::Write;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

const BUFFER_SIZE: usize = 32768;

fn strerror(e: &std::io::Error) -> String {
    // Display endet auf " (os error N)"; davor steht der strerror-Text wie bei FmtErrno
    let text = e.to_string();
    text.split(" (os error").next().unwrap_or("").to_string()
}

/// FileOutputStream (Mode::CREATE): tmp-Datei `<pfad>.tmp` mit O_EXCL, sonst Zieldatei direkt (O_TRUNC).
pub struct FileOut {
    path: PathBuf,
    /// Wie im Original: bleibt auch gesetzt, wenn die tmp-Datei nicht angelegt werden konnte.
    tmp_path: PathBuf,
    file: Option<fs::File>,
}

impl FileOut {
    /// Fehlertext wie FmtErrno("Failed to create {}", path).
    pub fn create(path: &Path) -> Result<FileOut, String> {
        let mut t = path.as_os_str().as_bytes().to_vec();
        t.extend_from_slice(b".tmp");
        let tmp_path = PathBuf::from(OsStr::from_bytes(&t));
        let _ = fs::remove_file(&tmp_path);
        let file = match fs::OpenOptions::new().write(true).create_new(true).open(&tmp_path) {
            Ok(f) => f,
            Err(_) => fs::OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true)
                .open(path)
                .map_err(|e| format!("Failed to create {}: {}", path.display(), strerror(&e)))?,
        };
        Ok(FileOut { path: path.to_path_buf(), tmp_path, file: Some(file) })
    }

    /// FileOutputStream::Write: ein write(2); weniger Bytes als verlangt gilt als ENOSPC.
    fn write(&mut self, src: &[u8]) -> Result<(), String> {
        let f = self.file.as_mut().unwrap();
        match f.write(src) {
            Err(e) => Err(format!("Failed to write to {}: {}", self.path.display(), strerror(&e))),
            Ok(n) if n < src.len() => {
                Err(format!("Failed to write to {}: {}", self.path.display(), strerror(&std::io::Error::from_raw_os_error(28))))
            }
            Ok(_) => Ok(()),
        }
    }

    /// FileOutputStream::Commit: schliessen, tmp-Datei umbenennen; bei Fehler tmp-Datei loeschen.
    pub fn commit(mut self) -> Result<(), String> {
        drop(self.file.take());
        if let Err(e) = fs::rename(&self.tmp_path, &self.path) {
            let _ = fs::remove_file(&self.tmp_path);
            return Err(format!("Failed to rename file: {}", strerror(&e)));
        }
        Ok(())
    }
}

impl Drop for FileOut {
    /// ~FileOutputStream: Cancel, solange nicht committet (tmp_path ist im Original immer gesetzt).
    fn drop(&mut self) {
        if self.file.take().is_some() {
            let _ = fs::remove_file(&self.tmp_path);
        }
    }
}

/// BufferedOutputStream. Ohne Senke: unbegrenzt im Speicher.
pub struct Os {
    pub buf: Vec<u8>,
    sink: Option<FileOut>,
    err: Option<String>,
}

impl Os {
    pub fn new() -> Os {
        Os { buf: Vec::new(), sink: None, err: None }
    }
    pub fn with_file(f: FileOut) -> Os {
        Os { buf: Vec::new(), sink: Some(f), err: None }
    }
    /// Erster Schreibfehler (im Original eine Ausnahme, die den Ablauf beendet).
    pub fn check(&self) -> Result<(), String> {
        match &self.err {
            Some(e) => Err(e.clone()),
            None => Ok(()),
        }
    }
    fn direct(&mut self, src: &[u8]) {
        if let Some(s) = self.sink.as_mut() {
            if let Err(e) = s.write(src) {
                self.err = Some(e);
            }
        }
    }
    /// BufferedOutputStream::Flush
    pub fn flush(&mut self) {
        if self.sink.is_none() || self.err.is_some() || self.buf.is_empty() {
            return;
        }
        let b = std::mem::take(&mut self.buf);
        self.direct(&b);
    }
    /// BufferedOutputStream::Write
    pub fn extend_from_slice(&mut self, src: &[u8]) {
        if self.err.is_some() {
            return;
        }
        if self.sink.is_none() || self.buf.len() + src.len() <= BUFFER_SIZE {
            self.buf.extend_from_slice(src);
            return;
        }
        self.flush();
        if self.err.is_some() {
            return;
        }
        if src.len() <= BUFFER_SIZE {
            self.buf.extend_from_slice(src);
            return;
        }
        self.direct(src);
    }
    pub fn push(&mut self, c: u8) {
        self.extend_from_slice(&[c]);
    }
    /// BufferedOutputStream::Fmt: erst vollstaendig formatieren, dann ein Write.
    pub fn write_fmt(&mut self, args: std::fmt::Arguments) -> std::fmt::Result {
        let s = std::fmt::format(args);
        self.extend_from_slice(s.as_bytes());
        Ok(())
    }
    /// bos.Flush(); fos.Commit()
    pub fn commit(&mut self) -> Result<(), String> {
        self.flush();
        self.check()?;
        match self.sink.take() {
            Some(s) => s.commit(),
            None => Ok(()),
        }
    }
}

impl Default for Os {
    fn default() -> Self {
        Os::new()
    }
}
