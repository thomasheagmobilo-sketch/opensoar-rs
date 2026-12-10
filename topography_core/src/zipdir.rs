// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Datenquelle der Prüfstütze (Gegenstück zu zzip): Dateien liegen im Speicher.
// Semantik wie ref/zip_stub bzw. die zzip-Aufrufe in shapelib: open_rb, fread, pread, seek, close.
use std::cell::Cell;
use std::collections::BTreeMap;
use std::rc::Rc;

pub struct ZipDir {
    pub files: BTreeMap<Vec<u8>, Rc<Vec<u8>>>,
    pub refcount: Cell<i32>,
}

impl ZipDir {
    #[allow(clippy::new_without_default)] // API 1:1 zu C++-Konstruktor
    pub fn new() -> Self {
        ZipDir { files: BTreeMap::new(), refcount: Cell::new(0) }
    }

    pub fn add(&mut self, name: &[u8], data: Vec<u8>) {
        self.files.insert(name.to_vec(), Rc::new(data));
    }

    /// zzip_dir_free (die Prüfstütze gibt nichts frei)
    pub fn dir_free(&self) {}
}

pub struct ZFile {
    data: Rc<Vec<u8>>,
    pos: usize,
}

/// zzip_open_rb: nicht gefunden oder dir == NULL -> None
pub fn zzip_open_rb(dir: Option<&ZipDir>, name: &[u8]) -> Option<ZFile> {
    let dir = dir?;
    dir.files.get(name).map(|d| ZFile { data: d.clone(), pos: 0 })
}

impl ZFile {
    /// zzip_fread: Rückgabe = gelesene Bytes / size
    pub fn fread(&mut self, buf: &mut [u8], size: usize, nmemb: usize) -> usize {
        let total = size * nmemb;
        let rest = self.data.len() - self.pos;
        let n = total.min(rest);
        buf[..n].copy_from_slice(&self.data[self.pos..self.pos + n]);
        self.pos += n;
        n / size
    }

    /// Lesezeiger am Dateiende: jedes weitere `fread` liefert 0.
    pub fn at_end(&self) -> bool {
        self.pos >= self.data.len()
    }

    /// zzip_pread: positionsunabhängig, Rückgabe = gelesene Bytes
    pub fn pread(&self, buf: &mut [u8], len: usize, offset: i64) -> usize {
        if offset < 0 || offset as u64 > self.data.len() as u64 {
            return 0;
        }
        let off = offset as usize;
        let n = len.min(self.data.len() - off);
        buf[..n].copy_from_slice(&self.data[off..off + n]);
        n
    }

    /// Länge der Datei in Byte.
    #[allow(clippy::len_without_is_empty)]
    pub fn len(&self) -> usize {
        self.data.len()
    }

    /// zzip_seek: Ziel nur in [0, size] gültig, sonst -1 ohne Änderung; Rückgabe = neue Position
    pub fn seek(&mut self, offset: i64, whence: i32) -> i64 {
        // Das Original ruft zzip_seek nur mit SEEK_SET (0) und SEEK_CUR (1) auf (mapxbase.c:202, maptree.c:517).
        let base: i64 = if whence == 1 { self.pos as i64 } else { 0 };
        let target = base.wrapping_add(offset);
        if target < 0 || target > self.data.len() as i64 {
            return -1;
        }
        self.pos = target as usize;
        target
    }
}
