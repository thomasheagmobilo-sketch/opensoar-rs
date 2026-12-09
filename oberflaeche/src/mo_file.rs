// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Language/MOFile.cpp: Lader für GNU-gettext-`.mo`-Dateien. Die Datei ist ein Byte-Slice, Zeichenketten
//! werden als Bereiche (Anfang, Länge) in diesem Slice gehalten. Die Bytefolge der Kopfwerte wird in der
//! Byte-Reihenfolge der Zielplattform gelesen (`from_ne_bytes`), genau wie der Zeiger-Zugriff im Original.

const HEADER_SIZE: usize = 28; // sizeof(mo_header): 7 x uint32_t
const ENTRY_SIZE: usize = 8; // sizeof(mo_table_entry)

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Pair {
    original: (usize, usize),
    translation: (usize, usize),
}

pub struct MoFile<'a> {
    raw: &'a [u8],
    native_byte_order: bool,
    strings: Vec<Pair>,
    count: u32,
}

impl<'a> MoFile<'a> {
    pub fn new(raw: &'a [u8]) -> Self {
        let mut f = MoFile { raw, native_byte_order: false, strings: Vec::new(), count: 0 };
        f.load();
        f
    }

    fn word(&self, i: usize) -> u32 {
        let o = i * 4;
        u32::from_ne_bytes([self.raw[o], self.raw[o + 1], self.raw[o + 2], self.raw[o + 3]])
    }

    fn import_uint32(&self, x: u32) -> u32 {
        if self.native_byte_order { x } else { x.swap_bytes() }
    }

    fn load(&mut self) {
        if self.raw.len() < HEADER_SIZE {
            return;
        }
        let magic = self.word(0);
        if magic == 0x950412de {
            self.native_byte_order = true;
        } else if magic == 0xde120495 {
            self.native_byte_order = false;
        } else {
            return; // invalid magic
        }

        let n = self.import_uint32(self.word(2));
        if n >= 0x100000 {
            return;
        }
        let original_table_offset = self.import_uint32(self.word(3)) as usize;
        let translation_table_offset = self.import_uint32(self.word(4)) as usize;

        // beide Tabellen müssen vollständig im Slice liegen
        let size = self.raw.len();
        let n_us = n as usize;
        if original_table_offset > size
            || translation_table_offset > size
            || n_us > (size - original_table_offset) / ENTRY_SIZE
            || n_us > (size - translation_table_offset) / ENTRY_SIZE
        {
            return;
        }

        let mut strings = vec![Pair { original: (0, 0), translation: (0, 0) }; n_us];
        for (i, s) in strings.iter_mut().enumerate() {
            match self.get_string(original_table_offset + i * ENTRY_SIZE) {
                Some(p) => s.original = p,
                None => return,
            }
        }
        for (i, s) in strings.iter_mut().enumerate() {
            match self.get_string(translation_table_offset + i * ENTRY_SIZE) {
                Some(p) => s.translation = p,
                None => return,
            }
        }
        self.strings = strings;
        self.count = n;
    }

    pub fn error(&self) -> bool {
        self.count == 0
    }

    pub fn count(&self) -> u32 {
        self.count
    }

    /// `MOFile::lookup`: `p` ist ein C-String (endet am ersten NUL); erster Treffer gewinnt.
    pub fn lookup(&self, p: &[u8]) -> Option<&'a [u8]> {
        self.lookup_range(p).map(|(o, l)| &self.raw[o..o + l])
    }

    /// Wie `lookup`, liefert aber die Lage (Anfang, Länge) der Übersetzung im Slice.
    pub fn lookup_range(&self, p: &[u8]) -> Option<(usize, usize)> {
        let p = &p[..p.iter().position(|&c| c == 0).unwrap_or(p.len())];
        for s in &self.strings[..self.count as usize] {
            if &self.raw[s.original.0..s.original.0 + s.original.1] == p {
                return Some(s.translation);
            }
        }
        None
    }

    pub fn pair(&self, i: usize) -> Option<((usize, usize), (usize, usize))> {
        self.strings.get(i).filter(|_| i < self.count as usize).map(|s| (s.original, s.translation))
    }

    fn get_string(&self, entry: usize) -> Option<(usize, usize)> {
        let size = self.raw.len();
        let b = |o: usize| u32::from_ne_bytes([self.raw[o], self.raw[o + 1], self.raw[o + 2], self.raw[o + 3]]);
        let length = self.import_uint32(b(entry));
        let offset = self.import_uint32(b(entry + 4));

        // `(offset + length)` ist im Original eine unsigned-Addition (32 Bit, läuft über)
        if offset as usize >= size || length as usize >= size || offset.wrapping_add(length) as usize >= size {
            return None; // overflow
        }
        let (offset, length) = (offset as usize, length as usize);
        // p[length] != 0 || strlen(p) != length
        if self.raw.get(offset + length) != Some(&0) {
            return None;
        }
        let strlen = self.raw[offset..].iter().position(|&c| c == 0).unwrap_or(size - offset);
        if strlen != length {
            return None; // invalid string
        }
        Some((offset, length))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w(v: &mut Vec<u8>, x: u32, flip: bool) {
        v.extend_from_slice(&(if flip { x.swap_bytes() } else { x }).to_ne_bytes());
    }

    /// Eine .mo-Datei mit einem Eintrag "ab" -> "xyz".
    fn mo(flip: bool) -> Vec<u8> {
        // n, Tabellenoffsets in der gewählten Byte-Reihenfolge neu schreiben
        let mut h = Vec::new();
        w(&mut h, if flip { 0xde120495 } else { 0x950412de }, false);
        for x in [0_u32, 1, 28, 36, 0, 0] {
            w(&mut h, x, flip);
        }
        w(&mut h, 2, flip);
        w(&mut h, 44, flip);
        w(&mut h, 3, flip);
        w(&mut h, 47, flip);
        h.extend_from_slice(b"ab\0xyz\0");
        h
    }

    #[test]
    fn beide_byte_reihenfolgen() {
        for flip in [false, true] {
            let d = mo(flip);
            let m = MoFile::new(&d);
            assert!(!m.error(), "flip={flip}");
            assert_eq!(m.lookup(b"ab"), Some(&b"xyz"[..]));
            assert_eq!(m.lookup(b"a"), None);
            assert_eq!(m.lookup(b"ab\0zz"), Some(&b"xyz"[..]));
        }
    }

    #[test]
    fn ungueltige_magic_und_zu_kurz() {
        let mut d = mo(false);
        d[0] ^= 1;
        assert!(MoFile::new(&d).error());
        assert!(MoFile::new(&mo(false)[..27]).error());
        assert!(MoFile::new(&[]).error());
    }

    #[test]
    fn tabelle_muss_im_slice_liegen() {
        let d = mo(false);
        // n=1 braucht 8 Byte: Original-Tabelle bei size-7 liegt nicht mehr im Slice
        let mut e = d.clone();
        let size = e.len() as u32;
        e[12..16].copy_from_slice(&(size - 7).to_ne_bytes());
        assert!(MoFile::new(&e).error());
    }

    #[test]
    fn n_grenze() {
        let mut d = mo(false);
        d[8..12].copy_from_slice(&0x100000_u32.to_ne_bytes());
        assert!(MoFile::new(&d).error());
        d[8..12].copy_from_slice(&0_u32.to_ne_bytes());
        assert!(MoFile::new(&d).error(), "n=0 bleibt Fehler (count=0)");
    }

    #[test]
    fn offset_und_laenge_grenzen() {
        let d = mo(false);
        let size = d.len() as u32;
        // Original: offset = size-1 (letztes Byte ist NUL), Länge 0 -> gültig
        let mut e = d.clone();
        e[28..32].copy_from_slice(&0_u32.to_ne_bytes());
        e[32..36].copy_from_slice(&(size - 1).to_ne_bytes());
        assert!(!MoFile::new(&e).error());
        // offset == size -> ungültig
        e[32..36].copy_from_slice(&size.to_ne_bytes());
        assert!(MoFile::new(&e).error());
        // offset+length == size-1+1 -> ungültig (>= size)
        e[28..32].copy_from_slice(&1_u32.to_ne_bytes());
        e[32..36].copy_from_slice(&(size - 1).to_ne_bytes());
        assert!(MoFile::new(&e).error());
        // 32-Bit-Überlauf: offset+length wickelt auf kleinen Wert
        e[28..32].copy_from_slice(&0xffff_ffff_u32.to_ne_bytes());
        e[32..36].copy_from_slice(&3_u32.to_ne_bytes());
        assert!(MoFile::new(&e).error());
    }

    #[test]
    fn fehlendes_abschluss_nul_und_eingebettetes_nul() {
        let d = mo(false);
        let mut e = d.clone();
        e[28..32].copy_from_slice(&3_u32.to_ne_bytes()); // Länge 3 statt 2: Byte hinter dem Text ist 'x'
        assert!(MoFile::new(&e).error());
        let mut e = d.clone();
        e[44] = 0; // "\0b" an Offset 44, Länge 2: strlen 0 != 2
        assert!(MoFile::new(&e).error());
    }

    #[test]
    fn erster_treffer_gewinnt() {
        // zwei Einträge mit gleichem Original
        let mut v = Vec::new();
        w(&mut v, 0x950412de, false);
        for x in [0_u32, 2, 28, 44, 0, 0] {
            w(&mut v, x, false);
        }
        for x in [1_u32, 60, 1, 60, 1, 62, 1, 64] {
            w(&mut v, x, false);
        }
        v.extend_from_slice(b"a\0b\0c\0");
        let m = MoFile::new(&v);
        assert!(!m.error());
        assert_eq!(m.lookup(b"a"), Some(&b"b"[..]));
    }
}
