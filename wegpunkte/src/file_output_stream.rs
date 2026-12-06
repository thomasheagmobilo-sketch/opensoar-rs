// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! io/FileOutputStream.cxx (POSIX ohne O_TMPFILE, nicht Linux) und io/BufferedOutputStream.cxx.

use crate::io_error::IoError;
use std::io::Write;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::OpenOptionsExt;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Create,
    AppendOrCreate,
}

fn os_path(path: &[u8]) -> &std::path::Path {
    std::path::Path::new(std::ffi::OsStr::from_bytes(path))
}

fn msg(prefix: &[u8], path: &[u8]) -> Vec<u8> {
    let mut m = prefix.to_vec();
    m.extend_from_slice(path);
    m
}

pub struct FileOutputStream {
    path: Vec<u8>,
    tmp_path: Option<Vec<u8>>,
    file: Option<std::fs::File>,
}

impl FileOutputStream {
    pub fn new(path: &[u8], mode: Mode) -> Result<Self, IoError> {
        let mut s = Self { path: path.to_vec(), tmp_path: None, file: None };
        match mode {
            Mode::Create => s.open_create()?,
            Mode::AppendOrCreate => s.open_append()?,
        }
        Ok(s)
    }

    fn open_create(&mut self) -> Result<(), IoError> {
        let mut tmp = self.path.clone();
        tmp.extend_from_slice(b".tmp");
        // Delete(tmp_path): Fehler werden ignoriert
        let _ = std::fs::remove_file(os_path(&tmp));
        let r = std::fs::OpenOptions::new().write(true).create_new(true).mode(0o666).open(os_path(&tmp));
        self.tmp_path = Some(tmp);
        if let Ok(f) = r {
            self.file = Some(f);
            return Ok(());
        }
        // Rückfall auf einfaches POSIX (tmp_path bleibt gesetzt)
        match std::fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o666).open(os_path(&self.path)) {
            Ok(f) => {
                self.file = Some(f);
                Ok(())
            }
            Err(e) => Err(IoError::from_io(&e, &msg(b"Failed to create ", &self.path))),
        }
    }

    fn open_append(&mut self) -> Result<(), IoError> {
        match std::fs::OpenOptions::new().append(true).create(true).mode(0o666).open(os_path(&self.path)) {
            Ok(f) => {
                self.file = Some(f);
                Ok(())
            }
            Err(e) => Err(IoError::from_io(&e, &msg(b"Failed to append to ", &self.path))),
        }
    }

    /// Write(span): ein write(2); negativ -> errno, kurz -> ENOSPC
    pub fn write(&mut self, src: &[u8]) -> Result<(), IoError> {
        let m = msg(b"Failed to write to ", &self.path);
        let f = self.file.as_mut().expect("offen");
        match f.write(src) {
            Err(e) => Err(IoError::from_io(&e, &m)),
            Ok(n) if n < src.len() => Err(IoError::system(28, &m)),
            Ok(_) => Ok(()),
        }
    }

    /// Cancel(): schließen und die temporäre Datei löschen (Original: Zieldatei bei CREATE nur ohne tmp_path; dieser Zweig ist hier nicht erreichbar)
    fn cancel(&mut self) {
        self.file = None;
        // Original: nur mit tmp_path (CREATE setzt ihn immer, ohne O_TMPFILE); APPEND_* kann man nicht zurückrollen
        if let Some(t) = self.tmp_path.clone() {
            self.delete(&t);
        }
    }

    fn delete(&self, p: &[u8]) {
        let _ = std::fs::remove_file(os_path(p));
    }

    /// Commit(): schließen, dann ggf. rename(tmp, path); bei Fehler tmp löschen
    pub fn commit(&mut self) -> Result<(), IoError> {
        let r = self.commit_inner();
        if r.is_err()
            && let Some(t) = self.tmp_path.clone()
        {
            self.delete(&t);
        }
        r
    }

    fn commit_inner(&mut self) -> Result<(), IoError> {
        // close(): ein Fehler ist bei einer normalen Datei nicht erzeugbar
        self.file = None;
        if let Some(t) = &self.tmp_path
            && let Err(e) = std::fs::rename(os_path(t), os_path(&self.path))
        {
            return Err(IoError::from_io(&e, b"Failed to rename file"));
        }
        Ok(())
    }
}

impl Drop for FileOutputStream {
    fn drop(&mut self) {
        if self.file.is_some() {
            self.cancel();
        }
    }
}

/// BufferedOutputStream (Puffer 32768)
pub struct BufferedOutputStream<'a> {
    os: &'a mut FileOutputStream,
    buffer: Vec<u8>,
}

const BUFFER_SIZE: usize = 32768;

impl<'a> BufferedOutputStream<'a> {
    pub fn new(os: &'a mut FileOutputStream) -> Self {
        Self { os, buffer: Vec::new() }
    }

    /// Zugriff auf den darunterliegenden Strom (C++: Referenz auf `os` bleibt beim Aufrufer)
    pub fn inner(&mut self) -> &mut FileOutputStream {
        self.os
    }

    fn append_to_buffer(&mut self, src: &[u8]) -> bool {
        if BUFFER_SIZE - self.buffer.len() < src.len() {
            return false;
        }
        self.buffer.extend_from_slice(src);
        true
    }

    pub fn write(&mut self, src: &[u8]) -> Result<(), IoError> {
        if self.append_to_buffer(src) {
            return Ok(());
        }
        self.flush()?;
        if self.append_to_buffer(src) {
            return Ok(());
        }
        self.os.write(src)
    }

    pub fn flush(&mut self) -> Result<(), IoError> {
        if self.buffer.is_empty() {
            return Ok(());
        }
        let b = std::mem::take(&mut self.buffer);
        match self.os.write(&b) {
            Ok(()) => Ok(()),
            Err(e) => {
                self.buffer = b;
                Err(e)
            }
        }
    }
}
