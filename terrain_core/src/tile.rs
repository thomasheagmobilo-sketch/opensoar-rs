// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! RasterTile.hpp/.cpp.

use crate::buffer::RasterBuffer;
use crate::types::{
    ByteReader, CacheError, RasterLocation, SUBPIXEL_BITS, SignedRasterLocation, TerrainHeight,
};

/// Eine Matrix wie `jas_matrix`: `numrows` mal `numcols` Werte lückenlos Zeile an Zeile in
/// einem Block (dort `data_`; `rows_[y]` zeigt auf `data_ + y * numcols`).
/// tempo3: vorher `&[Vec<i32>]` (eine Allokation je Zeile) - anderer Aufbau als im Original.
pub struct HeightMatrixIn<'a> {
    pub numrows: u32,
    pub numcols: u32,
    pub data: &'a [i32],
}

impl<'a> HeightMatrixIn<'a> {
    /// Zeile `y` (wie `rows_[y]`, aber auf `numcols` begrenzt).
    pub fn row(&self, y: usize) -> &'a [i32] {
        let w = self.numcols as usize;
        &self.data[y * w..][..w]
    }
}

/// i32 -> i16 (Kürzung wie `TerrainHeight(src[i])` im Original), ein Durchlauf über gleich
/// lange Slices. Eigene Funktion, damit Ziel und Quelle für den Übersetzer sicher getrennt
/// sind (keine Überlappungsprüfung zur Laufzeit) und die Schleife vektorisiert wird.
#[inline(never)]
pub fn narrow_into(dst: &mut [TerrainHeight], src: &[i32]) {
    assert_eq!(dst.len(), src.len());
    for (d, &s) in dst.iter_mut().zip(src) {
        *d = TerrainHeight::new(s as i16);
    }
}

#[derive(Clone, Debug, Default)]
pub struct RasterTile {
    pub start: RasterLocation,
    pub end: RasterLocation,
    pub size: RasterLocation,
    pub distance: u32,
    pub request: bool,
    pub buffer: RasterBuffer,
}

impl RasterTile {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set(&mut self, start: RasterLocation, end: RasterLocation) {
        self.start = start;
        self.end = end;
        self.size = end.wrapping_sub(start);
    }

    pub fn clear(&mut self) {
        self.size = RasterLocation::new(0, 0);
        self.request = false;
    }

    pub fn is_defined(&self) -> bool {
        self.size.x > 0 && self.size.y > 0
    }
    pub fn get_distance(&self) -> i32 {
        self.distance as i32
    }
    pub fn is_requested(&self) -> bool {
        self.request
    }
    pub fn set_request(&mut self) {
        self.request = true;
    }
    pub fn clear_request(&mut self) {
        self.request = false;
    }
    pub fn unload(&mut self) {
        self.buffer.reset();
    }
    pub fn is_loaded(&self) -> bool {
        self.buffer.is_defined()
    }

    /// Schreibt die 16 Byte `MetaData` (start.x, start.y, end.x, end.y).
    pub fn save_cache(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.start.x.to_le_bytes());
        out.extend_from_slice(&self.start.y.to_le_bytes());
        out.extend_from_slice(&self.end.x.to_le_bytes());
        out.extend_from_slice(&self.end.y.to_le_bytes());
    }

    pub fn load_cache(&mut self, r: &mut ByteReader) -> Result<(), CacheError> {
        let b = r.read_full(16)?;
        let u = |i: usize| u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
        self.set(RasterLocation::new(u(0), u(4)), RasterLocation::new(u(8), u(12)));
        Ok(())
    }

    pub fn calc_distance_to(&self, p: SignedRasterLocation) -> u32 {
        let dx1 = p.x.wrapping_sub(self.start.x as i32).wrapping_abs() as u32;
        let dx2 = (self.end.x as i32).wrapping_sub(p.x).wrapping_abs() as u32;
        let dy1 = p.y.wrapping_sub(self.start.y as i32).wrapping_abs() as u32;
        let dy2 = (self.end.y as i32).wrapping_sub(p.y).wrapping_abs() as u32;
        dx1.min(dx2).max(dy1.min(dy2))
    }

    pub fn check_tile_visibility(&mut self, view: SignedRasterLocation, radius: u32) -> bool {
        if !self.is_defined() {
            assert!(!self.is_loaded());
            return false;
        }
        self.distance = self.calc_distance_to(view);
        self.distance <= radius || self.is_loaded()
    }

    pub fn visibility_changed(&mut self, view: SignedRasterLocation, radius: u32) -> bool {
        self.request = false;
        self.check_tile_visibility(view, radius)
    }

    /// Kachel einsetzen. tempo3: Quelle ist ein Block (wie `jas_matrix`), also ein einziger
    /// Durchlauf über `width * height` Werte statt einer Schleife je Zeile;
    /// Ergebnis (Kürzung i32 -> i16, lückenlose Ablage Zeile an Zeile) unverändert.
    pub fn copy_from(&mut self, m: &HeightMatrixIn) {
        if !self.is_defined() {
            return;
        }
        self.buffer.resize(self.size);
        let n = m.numcols as usize * m.numrows as usize;
        narrow_into(&mut self.buffer.data.raw_mut()[..n], &m.data[..n]);
    }

    pub fn get_height(&self, p: RasterLocation) -> TerrainHeight {
        assert!(self.is_loaded());
        let p = p.wrapping_sub(self.start);
        assert!(p.x < self.size.x);
        assert!(p.y < self.size.y);
        self.buffer.get(p)
    }

    pub fn get_interpolated_height(&self, lx: u32, ly: u32, ix: u32, iy: u32) -> TerrainHeight {
        assert!(self.is_loaded());
        let lx = lx.wrapping_sub(self.start.x);
        if lx >= self.size.x {
            return TerrainHeight::INVALID;
        }
        let ly = ly.wrapping_sub(self.start.y);
        if ly >= self.size.y {
            return TerrainHeight::INVALID;
        }
        self.buffer.get_interpolated_xy(lx, ly, ix, iy)
    }

    pub fn scan_line(
        &self,
        a: RasterLocation,
        b: RasterLocation,
        dest: &mut [TerrainHeight],
        dest_size: u32,
        interpolate: bool,
    ) {
        let off = self.start.shl(SUBPIXEL_BITS);
        self.buffer
            .scan_line(a.wrapping_sub(off), b.wrapping_sub(off), dest, dest_size, interpolate);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Lcg(u64);
    impl Lcg {
        fn step(&mut self) -> u64 {
            self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            self.0 >> 11
        }
        /// Werte auch ausserhalb von i16 (Kürzung) und an den Grenzen
        fn wert(&mut self) -> i32 {
            const TAB: [i32; 8] = [0, -1, 32767, 32768, -32768, -32769, 65543, i32::MIN];
            let r = self.step();
            if r.is_multiple_of(5) { TAB[(r >> 8) as usize % 8] } else { (r >> 8) as i32 }
        }
    }

    /// Jede Länge 0..=200 (alle Reste zu 32er-, 4er- und Einzelschritt), gegen Einzelzuweisung.
    #[test]
    fn narrow_into_gleich_einzeln() {
        let mut g = Lcg(7);
        for n in 0..=200usize {
            let src: Vec<i32> = (0..n).map(|_| g.wert()).collect();
            let mut dst = vec![TerrainHeight::new(123); n];
            narrow_into(&mut dst, &src);
            for i in 0..n {
                assert_eq!(dst[i].get_value(), src[i] as i16, "n={n} i={i}");
            }
        }
    }

    #[test]
    #[should_panic]
    fn narrow_into_ungleiche_laenge() {
        narrow_into(&mut [TerrainHeight::new(0); 3], &[1, 2]);
    }

    /// copy_from gegen den Zeilenweg des Originals (`rows_[y][i]`), Breiten/Höhen 1..=67
    /// in Stichprobe; Zellen hinter dem beschriebenen Bereich bleiben unberührt.
    #[test]
    fn copy_from_gleich_zeilenweg() {
        let mut g = Lcg(11);
        for &(w, h) in &[(1u32, 1u32), (1, 9), (9, 1), (2, 3), (15, 4), (16, 16), (17, 5), (31, 2), (32, 3), (33, 7), (67, 3)] {
            let data: Vec<i32> = (0..w * h + 1).map(|_| g.wert()).collect();
            let mut t = RasterTile::new();
            t.set(RasterLocation::new(5, 6), RasterLocation::new(5 + w, 6 + h));
            // Puffer größer vorbelegen, dann schrumpft die Kachel nicht (GrowDiscard)
            t.buffer.resize(RasterLocation::new(w + 3, h + 2));
            for c in t.buffer.data.raw_mut() {
                *c = TerrainHeight::new(-7);
            }
            t.copy_from(&HeightMatrixIn { numrows: h, numcols: w, data: &data });
            let m = HeightMatrixIn { numrows: h, numcols: w, data: &data };
            let raw = t.buffer.data.raw();
            let mut k = 0;
            for y in 0..h as usize {
                let row = m.row(y);
                assert_eq!(row.len(), w as usize);
                for &s in row {
                    assert_eq!(raw[k].get_value(), s as i16, "w={w} h={h} k={k}");
                    k += 1;
                }
            }
            assert!(raw[k..].iter().all(|c| c.get_value() == -7));
            assert_eq!(t.buffer.get_size(), RasterLocation::new(w, h));
        }
    }

    /// Nicht definierte Kachel: nichts geschieht (kein Puffer).
    #[test]
    fn copy_from_undefiniert() {
        let mut t = RasterTile::new();
        t.copy_from(&HeightMatrixIn { numrows: 1, numcols: 1, data: &[5] });
        assert!(!t.is_loaded());
    }

    /// Zu kurzer Block: Panik statt Lesen hinter dem Ende.
    #[test]
    #[should_panic]
    fn copy_from_block_zu_kurz() {
        let mut t = RasterTile::new();
        t.set(RasterLocation::new(0, 0), RasterLocation::new(4, 4));
        t.copy_from(&HeightMatrixIn { numrows: 4, numcols: 4, data: &[0; 15] });
    }
}
