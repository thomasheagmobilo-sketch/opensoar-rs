// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/Volkslogger/dbbconv.h/.cpp (Klasse DBB).
//! Der Speicher ist wie im Original ein Block aus 0xff; die Kopfdaten `header` sind unsigned (u32),
//! daher steht `dslast` nach dem Konstruktor auf 0xffffffff (nicht 0xffff) -> `add_ds` fügt dann
//! nur Datensätze ein, wenn `open_dbb` einen Tabellenkopf mit end_offset 0xffff gelesen hat.

use crate::vl_util::to_upper_ascii as to_upper_ascii_pub;

pub const DBB_SIZE: usize = 0x3000;
pub const FRM_BEG: usize = 0x3000;
pub const FRM_SIZE: usize = 0x1000;
pub const SIZE: usize = DBB_SIZE + FRM_SIZE;

#[derive(Clone, Copy, Debug)]
pub struct Header {
    pub dsanzahl: u32,
    pub dslaenge: u32,
    pub keylaenge: u32,
    pub dsfirst: u32,
    pub dslast: u32,
}

#[derive(Clone, Debug)]
pub struct Dbb {
    pub dbcursor: usize,
    pub fdfcursor: usize,
    pub header: [Header; 8],
    pub buffer: Vec<u8>,
}

impl Dbb {
    /// DBB::DBB: memset 0xff, dbcursor = 48, Längen der Tabellen 0..3.
    #[allow(clippy::new_without_default)] // API 1:1 zu C++-Konstruktor
    pub fn new() -> Self {
        let mut header = [Header {
            dsanzahl: 0,
            dslaenge: 0xffff_ffff,
            keylaenge: 0xffff_ffff,
            dsfirst: 0xffff_ffff,
            dslast: 0xffff_ffff,
        }; 8];
        header[0].dslaenge = 13;
        header[0].keylaenge = 6;
        header[1].dslaenge = 16;
        header[1].keylaenge = 16;
        header[2].dslaenge = 7;
        header[2].keylaenge = 7;
        header[3].dslaenge = 144;
        header[3].keylaenge = 14;
        Self { dbcursor: 8 * 6, fdfcursor: 0, header, buffer: vec![0xff; SIZE] }
    }

    pub fn close_db(&mut self, kennung: usize) {
        let h = &mut self.header[kennung];
        h.dslast = h
            .dsfirst
            .wrapping_add(h.dsanzahl.wrapping_sub(1).wrapping_mul(h.dslaenge));
        let o = kennung * crate::vl_database::TABLE_HEADER_SIZE;
        let b = &mut self.buffer[o..o + 6];
        b[0..2].copy_from_slice(&(h.dsfirst as u16).to_be_bytes());
        b[2..4].copy_from_slice(&(h.dslaenge as u16).to_be_bytes());
        b[4] = h.dslaenge as u8;
        b[5] = h.keylaenge as u8;
    }

    /// DBB::open_dbb: bei start_offset 0xffff wird `src` nicht weitergeschoben (Original-Eigenheit).
    pub fn open_dbb(&mut self) {
        let mut src = 0usize;
        for i in 0..8 {
            let b = &self.buffer[src * 6..src * 6 + 6];
            if b[0] == 0xff && b[1] == 0xff {
                continue;
            }
            self.header[i].dsfirst = u16::from_be_bytes([b[0], b[1]]) as u32;
            self.header[i].dslast = u16::from_be_bytes([b[2], b[3]]) as u32;
            self.header[i].dslaenge = b[4] as u32;
            self.header[i].keylaenge = b[5] as u32;
            src += 1;
        }
    }

    pub fn add_ds(&mut self, kennung: usize, quelle: &[u8]) {
        let cursor = self.dbcursor;
        let h = &mut self.header[kennung];
        if cursor + (h.dslaenge as usize) < DBB_SIZE && h.dslast == 0xffff {
            if h.dsanzahl == 0 {
                h.dsfirst = cursor as u32;
            }
            let n = h.dslaenge as usize;
            self.buffer[cursor..cursor + n].copy_from_slice(&quelle[..n]);
            self.dbcursor += n;
            h.dsanzahl += 1;
        }
    }

    /// DBB::AddFDF: liefert den Offset der Nutzdaten im Puffer (None = voll).
    /// Das `assert(size + 2 <= 0xff)` des Originals fehlt im Referenzbau (noassert); die Länge wird
    /// wie `*fdf++ = size + 2` auf 8 Bit gekürzt.
    pub fn add_fdf_ptr(&mut self, id: u8, size: usize) -> Option<usize> {
        if self.fdfcursor + size + 2 > FRM_SIZE {
            return None;
        }
        let o = FRM_BEG + self.fdfcursor;
        self.fdfcursor += size + 2;
        self.buffer[o] = (size + 2) as u8;
        self.buffer[o + 1] = id;
        Some(o + 2)
    }

    pub fn add_fdf(&mut self, feldkennung: u8, feldlaenge: usize, quelle: &[u8]) {
        if let Some(d) = self.add_fdf_ptr(feldkennung, feldlaenge) {
            self.buffer[d..d + feldlaenge].copy_from_slice(&quelle[..feldlaenge]);
        }
    }

    /// DBB::AddFDFStringUpper: schreibt strlen Zeichen groß, das letzte Byte (NUL) bleibt 0xff.
    /// Ein leerer Text liest im Original hinter das Ende (UB); hier wird nur das erste Byte (NUL) geschrieben.
    pub fn add_fdf_string_upper(&mut self, id: u8, value: &[u8]) {
        let n = value.iter().position(|&c| c == 0).unwrap_or(value.len());
        let d = match self.add_fdf_ptr(id, n + 1) {
            Some(d) => d,
            None => return,
        };
        let mut k = 0usize;
        loop {
            self.buffer[d + k] = to_upper_ascii_pub(if k < n { value[k] } else { 0 });
            k += 1;
            if k >= n {
                break;
            }
        }
    }

    /// DBB::fdf_findfield: `sizeof(FRM_SIZE)` ist 8 (Größe von size_t) -> nur i < 8.
    pub fn fdf_findfield(&self, id: u8) -> i32 {
        let mut i = 0usize;
        while i < 8 {
            let fdf0 = self.buffer[FRM_BEG + i];
            let fdf1 = self.buffer[FRM_BEG + i + 1];
            if fdf1 == id {
                return i as i32;
            }
            if fdf0 == 0 {
                return -1;
            }
            i += fdf0 as usize;
        }
        -1
    }
}
