// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! io/FileCache.cpp (POSIX): Zwischenspeicher für aus einer Originaldatei abgeleitete Dateien.
//! Kopf der Cache-Datei: Magic (u32), dann `FileInfo` { mtime, size } der Originaldatei, roh geschrieben.
//! Maßstab ist libc++ (Android, Mac): `system_clock::time_point` zählt Mikrosekunden (i64), `FileInfo` hat 16 Byte,
//! die Datei also 4 + 16 Byte Kopf (Little Endian, wie arm64 und x86-64).
//! `Load` liefert den Leser hinter dem Kopf (hier die offene Datei); `Save` den Schreiber hinter dem Kopf.

use std::io::Read;
use std::os::unix::fs::MetadataExt;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::file_io::{delete, directory_create, path_of, FileError, FileOutputStream};

const FILE_CACHE_MAGIC: u32 = 0xab352f8b;

#[derive(Clone, Copy, PartialEq, Eq)]
struct FileInfo {
    /// Mikrosekunden seit 1970 (`from_time_t(st_mtime)`)
    mtime: i64,
    size: u64,
}

/// Mikrosekunden seit 1970; liegt die Uhr vor 1970, negativ.
fn micros_since_epoch(r: Result<std::time::Duration, std::time::SystemTimeError>) -> i64 {
    match r {
        Ok(d) => d.as_micros() as i64,
        Err(e) => -(e.duration().as_micros() as i64),
    }
}

impl FileInfo {
    fn is_future(&self) -> bool {
        self.mtime > micros_since_epoch(SystemTime::now().duration_since(UNIX_EPOCH))
    }

    fn to_bytes(self) -> [u8; 16] {
        let mut b = [0u8; 16];
        b[..8].copy_from_slice(&self.mtime.to_le_bytes());
        b[8..].copy_from_slice(&self.size.to_le_bytes());
        b
    }

    fn from_bytes(b: &[u8; 16]) -> FileInfo {
        FileInfo { mtime: i64::from_le_bytes(b[..8].try_into().unwrap()), size: u64::from_le_bytes(b[8..].try_into().unwrap()) }
    }
}

fn get_regular_file_info(path: &[u8]) -> Option<FileInfo> {
    let m = std::fs::metadata(path_of(path)).ok()?;
    if !m.is_file() {
        return None;
    }
    Some(FileInfo { mtime: m.mtime().wrapping_mul(1_000_000), size: m.size() })
}

pub struct FileCache {
    cache_path: Vec<u8>,
}

impl FileCache {
    pub fn new(cache_path: &[u8]) -> Self {
        FileCache { cache_path: cache_path.to_vec() }
    }

    /// `AllocatedPath::Build(cache_path, name)`: immer mit Trennzeichen dazwischen.
    pub fn make_cache_path(&self, name: &[u8]) -> Vec<u8> {
        let mut v = self.cache_path.clone();
        v.push(b'/');
        v.extend_from_slice(name);
        v
    }

    pub fn flush(&self, name: &[u8]) {
        delete(&self.make_cache_path(name));
    }

    /// `Load`: `None` = nullptr. Bei Erfolg die geöffnete Cache-Datei, gelesen bis hinter den Kopf.
    pub fn load(&self, name: &[u8], original_path: &[u8]) -> Option<std::fs::File> {
        let original_info = get_regular_file_info(original_path)?;
        let path = self.make_cache_path(name);
        let cached_info = get_regular_file_info(&path)?;

        /* if the original file is newer than the cache, discard the cache -
        unless the system clock is skewed (original file's modification time is in the future) */
        if original_info.mtime > cached_info.mtime && !original_info.is_future() {
            delete(&path);
            return None;
        }

        if let Ok(mut f) = std::fs::File::open(path_of(&path)) {
            // ReadT: je ein read() über die volle Länge, kürzer = "Unexpected end of file"
            let mut magic = [0u8; 4];
            if matches!(f.read(&mut magic), Ok(4)) {
                let mut info = [0u8; 16];
                if matches!(f.read(&mut info), Ok(16))
                    && u32::from_le_bytes(magic) == FILE_CACHE_MAGIC
                    && FileInfo::from_bytes(&info) == original_info
                {
                    return Some(f);
                }
            }
        }
        delete(&path);
        None
    }

    /// `Save`: wirft bei Fehler; sonst der Schreiber hinter dem Kopf (Aufrufer schreibt weiter und committet).
    pub fn save(&self, name: &[u8], original_path: &[u8]) -> Result<FileOutputStream, FileError> {
        let Some(original_info) = get_regular_file_info(original_path) else {
            return Err(FileError::Runtime("Cannot access cached file".to_string()));
        };
        directory_create(&self.cache_path);
        let path = self.make_cache_path(name);
        delete(&path);
        let mut os = FileOutputStream::create(&path)?;
        os.write(&FILE_CACHE_MAGIC.to_le_bytes())?;
        os.write(&original_info.to_bytes())?;
        Ok(os)
    }
}

#[cfg(test)]
mod tests_uhr {
    use super::*;

    #[test]
    fn uhr_vor_1970_negativ() {
        let vor = UNIX_EPOCH.duration_since(SystemTime::now());
        assert!(micros_since_epoch(vor) < 0);
    }
}
