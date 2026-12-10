// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! ZIP-Leser mit dem Verhalten von zzip (ohne mmap): Trailer-Suche, Zentralverzeichnis, Entpacken.
//! `ZipArchive` entspricht `io/ZipArchive`, `ZipReader` entspricht `io/ZipReader`.

use crate::inflate::{Inflate, Ret};
use crate::io_error::IoError;

#[derive(Clone, Debug)]
struct Entry {
    name: Vec<u8>,
    compr: u8,
    csize: u32,
    usize_: u32,
    offset: u32,
}

pub struct ZipArchive {
    data: Vec<u8>,
    entries: Vec<Entry>,
}

fn g16(d: &[u8], o: usize) -> u64 {
    (0..2).fold(0u64, |a, i| a | (*d.get(o + i).unwrap_or(&0) as u64) << (8 * i))
}
fn g32(d: &[u8], o: usize) -> u64 {
    (0..4).fold(0u64, |a, i| a | (*d.get(o + i).unwrap_or(&0) as u64) << (8 * i))
}
fn g64(d: &[u8], o: usize) -> u64 {
    (0..8).fold(0u64, |a, i| a | (*d.get(o + i).unwrap_or(&0) as u64) << (8 * i))
}

struct Trailer {
    entries: i32,
    rootsize: i64,
    rootseek: i64,
    /// Dateioffset des 32-Bit-Trailers, sonst "unendlich"
    trailer_offset: i64,
}

/// __zzip_fetch_disk_trailer; None = Fehler
fn fetch_trailer(data: &[u8]) -> Option<Trailer> {
    let filesize = data.len() as i64;
    if filesize < 22 {
        return None;
    }
    let mut offset = filesize;
    loop {
        if offset <= 0 {
            return None;
        }
        if filesize - offset > 64 * 1024 {
            return None;
        }
        let mut pagesize: i64 = 2048;
        let mut maplen: i64;
        if offset == filesize && filesize > pagesize {
            offset -= pagesize;
        }
        if offset < pagesize {
            maplen = offset + pagesize;
            offset = 0;
        } else {
            offset -= pagesize;
            maplen = 2 * pagesize;
            if offset & (pagesize - 1) != 0 {
                pagesize -= offset & (pagesize - 1);
                offset += pagesize;
                maplen -= pagesize;
            }
        }
        if offset + maplen > filesize {
            maplen = filesize - offset;
        }
        let win = &data[offset as usize..(offset + maplen) as usize];
        let end = win.len();
        let mut tail = end as i64 - 1;
        while tail >= 0 {
            let t = tail as usize;
            if win[t] == b'P' {
                let rest = end - t;
                if rest >= 20 && win[t..].starts_with(b"PK\x05\x06") {
                    let entries = g16(win, t + 8) as i32;
                    let rootsize = g32(win, t + 12) as i64;
                    let rootseek = g32(win, t + 16) as i64;
                    if rootseek >= filesize || rootseek.wrapping_add(rootsize) >= filesize {
                        return None;
                    }
                    return Some(Trailer {
                        entries,
                        rootsize,
                        rootseek,
                        trailer_offset: offset + tail,
                    });
                }
                if rest >= 54 && win[t..].starts_with(b"PK\x06\x06") {
                    let entries = g64(win, t + 24) as i32;
                    let rootsize = g64(win, t + 40) as i64; // zzip_off64_t, nicht abgeschnitten
                    let rootseek = g64(win, t + 48) as i64;
                    if rootseek < 0 || rootsize < 0 {
                        return None;
                    }
                    if rootseek >= filesize || rootseek.wrapping_add(rootsize) >= filesize {
                        return None;
                    }
                    return Some(Trailer { entries, rootsize, rootseek, trailer_offset: i64::MAX / 4 });
                }
            }
            tail -= 1;
        }
    }
}

fn parse_root(data: &[u8], tr: &Trailer) -> Option<Vec<Entry>> {
    let filesize = data.len() as i64;
    let rootsize = tr.rootsize;
    let mut rootseek = tr.rootseek;
    // __correct_rootseek
    if rootseek > tr.trailer_offset - rootsize {
        rootseek = tr.trailer_offset - rootsize;
    }
    let zz_entries = tr.entries;
    if zz_entries <= 0 || rootsize < 0 || rootseek < 0 || rootseek >= filesize {
        return None;
    }
    let mut out = Vec::new();
    let mut entries: i32 = 0;
    let mut zz_offset: i64 = 0;
    loop {
        if entries >= zz_entries {
            break;
        }
        let at = (rootseek + zz_offset) as usize;
        if at + 46 > data.len() {
            return None;
        }
        let h = &data[at..at + 46];
        if zz_offset + 46 > rootsize {
            break;
        }
        if &h[0..4] != b"PK\x01\x02" {
            break;
        }
        let compr = g16(h, 10) as u8; // d_compr ist uint8_t: die Zuweisung schneidet ab, der Vergleich `> 255` im Original greift nie
        let namlen = g16(h, 28) as i64;
        let extras = g16(h, 30) as i64;
        let comment = g16(h, 32) as i64;
        if zz_offset + 46 + namlen > rootsize {
            break;
        }
        let nat = at + 46;
        // nat + namlen <= rootseek + rootsize < filesize (Prüfungen im Trailer und oben), liegt also immer in der Datei
        let mut name = data.get(nat..nat + namlen as usize).unwrap_or_default().to_vec();
        if let Some(z) = name.iter().position(|&c| c == 0) {
            name.truncate(z);
        }
        zz_offset += 46 + namlen + extras + comment;
        if zz_offset > rootsize {
            entries += 1;
            break;
        }
        out.push(Entry {
            name,
            compr,
            csize: g32(h, 20) as u32,
            usize_: g32(h, 24) as u32,
            offset: g32(h, 42) as u32,
        });
        entries += 1;
    }
    if entries != zz_entries {
        return None;
    }
    Some(out)
}

impl ZipArchive {
    /// zzip_dir_open mit Anhängen von ".zip"/".ZIP", wenn die Datei nicht geöffnet werden kann
    pub fn open(path: &[u8]) -> Result<Self, IoError> {
        let fail = || {
            let mut m = b"Failed to open ZIP archive ".to_vec();
            m.extend_from_slice(path);
            IoError::runtime(&m)
        };
        let data = {
            use std::os::unix::ffi::OsStrExt;
            let p = std::path::Path::new(std::ffi::OsStr::from_bytes(path));
            let mut res = std::fs::File::open(p).ok().map(|f| (f, p.to_path_buf()));
            if res.is_none() {
                for ext in [&b".zip"[..], &b".ZIP"[..]] {
                    let mut q = path.to_vec();
                    q.extend_from_slice(ext);
                    let qp = std::path::PathBuf::from(std::ffi::OsStr::from_bytes(&q));
                    if let Ok(f) = std::fs::File::open(&qp) {
                        res = Some((f, qp));
                        break;
                    }
                }
            }
            let (mut f, _) = res.ok_or_else(fail)?;
            let mut v = Vec::new();
            std::io::Read::read_to_end(&mut f, &mut v).map_err(|_| fail())?;
            v
        };
        let tr = fetch_trailer(&data).ok_or_else(fail)?;
        let entries = parse_root(&data, &tr).ok_or_else(fail)?;
        Ok(Self { data, entries })
    }

    /// zzip_dir_stat != 0
    pub fn exists(&self, name: &[u8]) -> bool {
        self.entries.iter().any(|e| e.name == name)
    }

    /// zzip_dir_read, bis keiner mehr kommt
    pub fn names(&self) -> Vec<Vec<u8>> {
        self.entries.iter().map(|e| e.name.clone()).collect()
    }

    /// zzip_file_open; None = nicht gefunden oder Fehler
    fn file_open(&self, name: &[u8]) -> Option<ZipFile<'_>> {
        let e = self.entries.iter().find(|e| e.name == name)?;
        if e.compr != 0 && e.compr != 8 {
            return None;
        }
        let d = &self.data;
        let off = e.offset as usize;
        if off + 30 > d.len() || &d[off..off + 4] != b"PK\x03\x04" {
            return None;
        }
        let namlen = g16(d, off + 26) as usize;
        let extras = g16(d, off + 28) as usize;
        let dataoffset = off + 30 + namlen + extras;
        let avail = d.len().saturating_sub(dataoffset);
        let have = (e.csize as usize).min(avail);
        Some(ZipFile {
            data: d,
            dataoffset,
            compr: e.compr,
            restlen: e.usize_ as u64,
            size: e.usize_ as u64,
            beyond: e.csize as usize > have,
            have,
            ip: 0,
            fdpos: dataoffset,
            inf: Inflate::init(),
        })
    }
}

struct ZipFile<'a> {
    data: &'a [u8],
    dataoffset: usize,
    compr: u8,
    restlen: u64,
    size: u64,
    /// csize reicht über das Dateiende hinaus
    beyond: bool,
    have: usize,
    ip: usize,
    fdpos: usize,
    inf: Inflate,
}

impl ZipFile<'_> {
    /// zzip_file_read; None = Fehler (-1)
    fn read(&mut self, dest: &mut [u8]) -> Option<usize> {
        if self.restlen == 0 {
            return Some(0);
        }
        let l = (dest.len() as u64).min(self.restlen) as usize;
        if self.compr == 0 {
            let avail = self.data.len().saturating_sub(self.fdpos);
            let rv = l.min(avail);
            // w32: Der Datenanfang laut lokalem Kopf kann hinter dem Dateiende liegen; das Original liest dort 0 Byte.
            dest[..rv].copy_from_slice(&self.data[self.fdpos.min(self.data.len())..][..rv]);
            self.fdpos += rv;
            if rv > 0 {
                self.restlen -= rv as u64;
            }
            return Some(rv);
        }
        let input = &self.data[self.dataoffset.min(self.data.len())..self.dataoffset.min(self.data.len()) + self.have];
        let mut op = 0usize;
        loop {
            if self.ip >= input.len() && self.beyond {
                return None;
            }
            let start = op;
            let r = self.inf.inflate(input, &mut self.ip, &mut dest[..l], &mut op);
            match r {
                Ret::StreamEnd => self.restlen = 0,
                Ret::Ok => self.restlen -= (op - start) as u64,
                _ => return None,
            }
            if !(self.restlen != 0 && op < l) {
                break;
            }
        }
        Some(op)
    }
}

/// io/ZipReader
pub struct ZipReader<'a> {
    file: ZipFile<'a>,
    error: Option<IoError>,
}

impl<'a> ZipReader<'a> {
    pub fn new(archive: &'a ZipArchive, filename: &[u8]) -> Result<Self, IoError> {
        match archive.file_open(filename) {
            Some(file) => Ok(Self { file, error: None }),
            None => {
                let mut m = b"Failed to open '".to_vec();
                m.extend_from_slice(filename);
                m.extend_from_slice(b"' from ZIP file");
                Err(IoError::runtime(&m))
            }
        }
    }

    pub fn read(&mut self, dest: &mut [u8]) -> Result<usize, IoError> {
        self.file.read(dest).ok_or_else(|| IoError::runtime(b"Failed to read from ZIP file"))
    }

    /// `ZZIP_STAT::st_size` ist ein `int`: ab 2 GiB wird der Wert vorzeichenerweitert (w32).
    pub fn get_size(&self) -> u64 {
        self.file.size as u32 as i32 as u64
    }

    /// zzip_tell: unkomprimierte Größe minus restlen
    pub fn get_position(&self) -> u64 {
        self.file.size - self.file.restlen
    }
}

impl crate::buffered_reader::ByteSource for ZipReader<'_> {
    fn read(&mut self, dest: &mut [u8]) -> usize {
        match ZipReader::read(self, dest) {
            Ok(n) => n,
            Err(e) => {
                self.error = Some(e);
                0
            }
        }
    }

    fn take_error(&mut self) -> Option<IoError> {
        self.error.take()
    }
}
