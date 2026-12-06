// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! RasterTile.hpp/.cpp.

use crate::buffer::RasterBuffer;
use crate::types::{
    ByteReader, CacheError, RasterLocation, SUBPIXEL_BITS, SignedRasterLocation, TerrainHeight,
};

/// Eine Matrix wie `jas_matrix` (nur Zeilen/Spalten und Werte).
pub struct HeightMatrixIn<'a> {
    pub numrows: u32,
    pub numcols: u32,
    pub rows: &'a [Vec<i32>],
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

    /// Kachel einsetzen. tempo1: Zielbereich einmal als Slice geschnitten, je Zeile
    /// `zip` statt Einzelindex (keine Grenzprüfung/Neuholen von `raw_mut()` je Element);
    /// Ergebnis (Kürzung i32 -> i16, lückenlose Ablage Zeile an Zeile) unverändert.
    pub fn copy_from(&mut self, m: &HeightMatrixIn) {
        if !self.is_defined() {
            return;
        }
        self.buffer.resize(self.size);
        let width = m.numcols as usize;
        let height = m.numrows as usize;
        if width == 0 {
            return;
        }
        let dst = &mut self.buffer.data.raw_mut()[..width * height];
        for (d_row, src) in dst.chunks_exact_mut(width).zip(&m.rows[..height]) {
            for (d, &s) in d_row.iter_mut().zip(&src[..width]) {
                *d = TerrainHeight::new(s as i16);
            }
        }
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
