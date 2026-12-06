// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! io/FileReader.cxx (POSIX): Öffnen, Lesen, Größe.

use crate::buffered_reader::ByteSource;
use crate::io_error::IoError;
use std::io::Read;
use std::os::unix::ffi::OsStrExt;

pub struct FileReader {
    file: std::fs::File,
    error: Option<IoError>,
}

fn os_path(path: &[u8]) -> &std::path::Path {
    std::path::Path::new(std::ffi::OsStr::from_bytes(path))
}

impl FileReader {
    /// FileReader(Path): bei Fehler `FmtErrno("Failed to open '{}'", path)`
    pub fn open(path: &[u8]) -> Result<Self, IoError> {
        match std::fs::File::open(os_path(path)) {
            Ok(file) => Ok(Self { file, error: None }),
            Err(e) => {
                let mut m = b"Failed to open '".to_vec();
                m.extend_from_slice(path);
                m.push(b'\'');
                Err(IoError::from_io(&e, &m))
            }
        }
    }

    /// GetPosition(): lseek(fd, 0, SEEK_CUR)
    pub fn get_position(&mut self) -> u64 {
        use std::io::Seek;
        self.file.stream_position().unwrap_or(u64::MAX)
    }

    /// GetSize(): fstat st_size
    pub fn get_size(&self) -> u64 {
        // fstat auf einer offenen Datei kann nicht scheitern (nur EIO/EOVERFLOW); u64::MAX = (uint64)-1 des Originals
        self.file.metadata().map(|m| m.len()).unwrap_or(u64::MAX)
    }
}

impl ByteSource for FileReader {
    fn read(&mut self, dest: &mut [u8]) -> usize {
        match self.file.read(dest) {
            Ok(n) => n,
            Err(e) => {
                self.error = Some(IoError::from_io(&e, b"Failed to read from file"));
                0
            }
        }
    }

    fn take_error(&mut self) -> Option<IoError> {
        self.error.take()
    }
}
