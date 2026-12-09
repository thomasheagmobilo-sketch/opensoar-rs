// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! AllocatedGrid (util), RasterBuffer.hpp/.cpp (ohne Decoder).

use crate::dda::Dda;
use crate::types::{RasterLocation, SUBPIXEL_BITS, TerrainHeight, calc_subpixel};

/// `AllocatedGrid<T>`: wächst nur (`GrowDiscard`), schrumpft nie;
/// Altdaten bleiben bei Verkleinerung stehen.
#[derive(Clone, Debug)]
pub struct AllocatedGrid<T> {
    array: Vec<T>,
    width: u32,
    height: u32,
}

impl<T: Clone + Default> AllocatedGrid<T> {
    pub fn new() -> Self {
        AllocatedGrid { array: Vec::new(), width: 0, height: 0 }
    }
    pub fn is_defined(&self) -> bool {
        !self.array.is_empty()
    }
    pub fn get_width(&self) -> u32 {
        self.width
    }
    pub fn get_height(&self) -> u32 {
        self.height
    }
    /// `GetSize()` = Breite mal Höhe
    pub fn get_size(&self) -> usize {
        self.width as usize * self.height as usize
    }
    /// Kapazität des Arrays (für Treiber/Prüfung)
    pub fn capacity(&self) -> usize {
        self.array.len()
    }
    pub fn get(&self, x: u32, y: u32) -> &T {
        assert!(x < self.width);
        assert!(y < self.height);
        &self.array[y as usize * self.width as usize + x as usize]
    }
    pub fn get_mut(&mut self, x: u32, y: u32) -> &mut T {
        assert!(x < self.width);
        assert!(y < self.height);
        &mut self.array[y as usize * self.width as usize + x as usize]
    }
    pub fn get_linear(&self, i: usize) -> &T {
        assert!(i < self.get_size());
        &self.array[i]
    }
    pub fn get_linear_mut(&mut self, i: usize) -> &mut T {
        assert!(i < self.get_size());
        &mut self.array[i]
    }
    /// Zugriff auf das ganze Array (Kapazität), wie `begin()` in C++.
    pub fn raw(&self) -> &[T] {
        &self.array
    }
    pub fn raw_mut(&mut self) -> &mut [T] {
        &mut self.array
    }
    pub fn reset(&mut self) {
        self.width = 0;
        self.height = 0;
        self.array = Vec::new();
    }
    pub fn grow_discard(&mut self, w: u32, h: u32) {
        let n = w.wrapping_mul(h) as usize;
        if n > self.array.len() {
            self.array = vec![T::default(); n];
        }
        self.width = w;
        self.height = h;
    }
}

impl<T: Clone + Default> Default for AllocatedGrid<T> {
    fn default() -> Self {
        Self::new()
    }
}

/// Schnelle Pixelfolge nur mit Addition (RasterBuffer.cpp).
struct PixelIterator {
    error: i32,
    src_increment: i32,
    dest_increment: i32,
}

impl PixelIterator {
    fn new(src_size: u32, dest_size: u32) -> Self {
        PixelIterator {
            error: 0,
            src_increment: dest_size as i32,
            dest_increment: src_size as i32,
        }
    }
    fn next(&mut self) -> u32 {
        if self.error < 0 {
            self.error = self.error.wrapping_add(self.dest_increment);
            return 0;
        }
        self.error = self.error.wrapping_add(self.dest_increment);
        let mut n = 0u32;
        while self.error >= self.src_increment {
            self.error = self.error.wrapping_sub(self.src_increment);
            n += 1;
        }
        n
    }
}

#[derive(Clone, Debug, Default)]
pub struct RasterBuffer {
    pub data: AllocatedGrid<TerrainHeight>,
}

impl RasterBuffer {
    pub fn new() -> Self {
        RasterBuffer { data: AllocatedGrid::new() }
    }
    pub fn is_defined(&self) -> bool {
        self.data.is_defined()
    }
    pub fn get_size(&self) -> RasterLocation {
        RasterLocation::new(self.data.get_width(), self.data.get_height())
    }
    pub fn get_fine_size(&self) -> RasterLocation {
        self.get_size().shl(SUBPIXEL_BITS)
    }
    pub fn reset(&mut self) {
        self.data.reset();
    }
    pub fn resize(&mut self, size: RasterLocation) {
        assert!(size.x > 0);
        assert!(size.y > 0);
        self.data.grow_discard(size.x, size.y);
    }
    pub fn get(&self, p: RasterLocation) -> TerrainHeight {
        *self.data.get(p.x, p.y)
    }

    fn linear(&self, p: RasterLocation) -> usize {
        assert!(p.x < self.data.get_width());
        assert!(p.y < self.data.get_height());
        p.y as usize * self.data.get_width() as usize + p.x as usize
    }

    pub fn get_interpolated_xy(&self, lx: u32, ly: u32, ix: u32, iy: u32) -> TerrainHeight {
        assert!(self.is_defined());
        let size = self.get_size();
        Self::interp_raw(self.data.raw(), size.x, size.y, lx, ly, ix, iy)
    }

    /// Kern von `get_interpolated_xy` mit vorab geholter Rastergröße (tempo2: Schleifen in
    /// `scan_line` holen Größe und Rohfeld einmal statt je Punkt). Gleiche Prüfungen und Rechnung.
    #[inline(always)]
    fn interp_raw(raw: &[TerrainHeight], w: u32, h: u32, lx: u32, ly: u32, ix: u32, iy: u32) -> TerrainHeight {
        assert!(lx < w);
        assert!(ly < h);
        assert!(ix < 0x100);
        assert!(iy < 0x100);
        let dx: usize = if lx == w.wrapping_sub(1) { 0 } else { 1 };
        let dy: usize = if ly == h.wrapping_sub(1) { 0 } else { w as usize };
        let base = ly as usize * w as usize + lx as usize;
        let tm = raw[base];
        let t10 = raw[base + dx];
        let t01 = raw[base + dy];
        let t11 = raw[base + dx + dy];
        if tm.is_special() || t10.is_special() || t01.is_special() || t11.is_special() {
            return tm;
        }
        let kx = 0x100u32 - ix;
        let ky = 0x100u32 - iy;
        let v = |t: TerrainHeight| t.get_value() as i32 as u32;
        let sum = v(tm)
            .wrapping_mul(kx)
            .wrapping_mul(ky)
            .wrapping_add(v(t10).wrapping_mul(ix).wrapping_mul(ky))
            .wrapping_add(v(t01).wrapping_mul(kx).wrapping_mul(iy))
            .wrapping_add(v(t11).wrapping_mul(ix).wrapping_mul(iy));
        TerrainHeight::new((sum >> 16) as i16)
    }

    pub fn get_interpolated(&self, p: RasterLocation) -> TerrainHeight {
        let (px, ix) = calc_subpixel(p.x);
        if px >= self.get_size().x {
            return TerrainHeight::INVALID;
        }
        let (py, iy) = calc_subpixel(p.y);
        if py >= self.get_size().y {
            return TerrainHeight::INVALID;
        }
        self.get_interpolated_xy(px, py, ix, iy)
    }

    pub fn scan_horizontal_line(
        &self,
        ax: u32,
        bx: u32,
        y: u32,
        buffer: &mut [TerrainHeight],
        size: u32,
        interpolate: bool,
    ) {
        let fine = self.get_fine_size();
        assert!(ax < fine.x);
        assert!(bx < fine.x);
        assert!(y < fine.y);
        assert!(size > 0);
        let mut size = size;
        let mut out = 0usize;
        if size == 1 {
            buffer[0] = self.get(RasterLocation::new(ax >> SUBPIXEL_BITS, y >> SUBPIXEL_BITS));
            return;
        }
        let dx = bx.wrapping_sub(ax) as i32;
        let limit = 2u32.wrapping_mul(size) << SUBPIXEL_BITS;
        if interpolate && (dx.wrapping_abs() as u32) < limit {
            let (cy, iy) = calc_subpixel(y);
            size -= 1;
            assert!(self.is_defined());
            let (w, h) = (self.data.get_width(), self.data.get_height());
            let raw = self.data.raw();
            let mut dda = Dda::new(dx, size as i32);
            for slot in &mut buffer[..size as usize + 1] {
                let (cx, ix) = calc_subpixel(ax.wrapping_add(dda.step() as u32));
                *slot = Self::interp_raw(raw, w, h, cx, cy, ix, iy);
            }
        } else if dx > 0 {
            let mut src = self.linear(RasterLocation::new(
                ax >> SUBPIXEL_BITS,
                y >> SUBPIXEL_BITS,
            ));
            let mut it = PixelIterator::new((dx >> SUBPIXEL_BITS) as u32, size);
            let raw = self.data.raw();
            while out != size as usize {
                buffer[out] = raw[src];
                out += 1;
                src += it.next() as usize;
            }
        } else {
            let src = self.linear(RasterLocation::new(0, y >> SUBPIXEL_BITS));
            let raw = self.data.raw();
            size -= 1;
            let mut dda = Dda::new(dx, size as i32);
            for slot in &mut buffer[..size as usize + 1] {
                let cx = ax.wrapping_add(dda.step() as u32);
                *slot = raw[src + (cx >> SUBPIXEL_BITS) as usize];
            }
        }
    }

    pub fn scan_line(
        &self,
        a: RasterLocation,
        b: RasterLocation,
        buffer: &mut [TerrainHeight],
        size: u32,
        interpolate: bool,
    ) {
        let fine = self.get_fine_size();
        assert!(a.x < fine.x);
        assert!(a.y < fine.y);
        assert!(b.x < fine.x);
        assert!(b.y < fine.y);
        assert!(size > 0);
        if a.y == b.y {
            self.scan_horizontal_line(a.x, b.x, a.y, buffer, size, interpolate);
            return;
        }
        if size == 1 {
            buffer[0] = self.get(a.shr(SUBPIXEL_BITS));
            return;
        }
        let size = size - 1;
        let dxv = b.x.wrapping_sub(a.x) as i32;
        let dyv = b.y.wrapping_sub(a.y) as i32;
        let limit = 2u32.wrapping_mul(size) << SUBPIXEL_BITS;
        if interpolate && ((dxv.wrapping_abs().wrapping_add(dyv.wrapping_abs())) as u32) < limit {
            assert!(self.is_defined());
            let (w, h) = (self.data.get_width(), self.data.get_height());
            let raw = self.data.raw();
            let mut ddx = Dda::new(dxv, size as i32);
            let mut ddy = Dda::new(dyv, size as i32);
            for slot in &mut buffer[..size as usize + 1] {
                let (cx, ix) = calc_subpixel(a.x.wrapping_add(ddx.step() as u32));
                let (cy, iy) = calc_subpixel(a.y.wrapping_add(ddy.step() as u32));
                *slot = Self::interp_raw(raw, w, h, cx, cy, ix, iy);
            }
        } else {
            let mut ddx = Dda::new(dxv, size as i32);
            let mut ddy = Dda::new(dyv, size as i32);
            for slot in &mut buffer[..size as usize + 1] {
                let c = RasterLocation::new(
                    a.x.wrapping_add(ddx.step() as u32),
                    a.y.wrapping_add(ddy.step() as u32),
                );
                *slot = self.get(c.shr(SUBPIXEL_BITS));
            }
        }
    }

    pub fn scan_line_checked(
        &self,
        mut a: RasterLocation,
        mut b: RasterLocation,
        buffer: &mut [TerrainHeight],
        size: u32,
        interpolate: bool,
    ) {
        let fine = self.get_fine_size();
        if a.x >= fine.x {
            a.x = fine.x - 1;
        }
        if a.y >= fine.y {
            a.y = fine.y - 1;
        }
        if b.x >= fine.x {
            b.x = fine.x - 1;
        }
        if b.y >= fine.y {
            b.y = fine.y - 1;
        }
        self.scan_line(a, b, buffer, size, interpolate);
    }

    /// `GetMaximum()`: erstes Maximum (Komparator `a < b`).
    pub fn get_maximum(&self) -> TerrainHeight {
        if !self.is_defined() {
            return TerrainHeight::new(0);
        }
        let n = self.data.get_size();
        let raw = self.data.raw();
        let mut best = raw[0];
        for &t in &raw[1..n] {
            if best.get_value() < t.get_value() {
                best = t;
            }
        }
        best
    }
}
