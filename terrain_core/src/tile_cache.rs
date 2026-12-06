// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! RasterTileCache.hpp/.cpp (ohne Decoder: `SkipMarkerSegment`/`MarkerSegment`
//! gehören zum Loader und sind NICHT übersetzt; Segmente setzt `append_segment`).

use crate::buffer::{AllocatedGrid, RasterBuffer};
use crate::libcxx_sort::sort_by;
use crate::tile::{HeightMatrixIn, RasterTile};
use crate::types::{
    ByteReader, CacheError, OVERVIEW_BITS, RasterLocation, SUBPIXEL_BITS, SignedRasterLocation,
    TerrainHeight, calc_subpixel, to_overview, to_overview_ceil,
};
use geo_core::geo_bounds::GeoBounds;
use geo_core::geo_point::GeoPoint;
use math_core::angle::Angle;

pub const RASTER_SLOPE_FACT: u32 = 12;
pub const MAX_RTC_TILES: usize = 4096;
#[cfg(target_os = "android")]
pub const MAX_ACTIVE_TILES: usize = 128;
#[cfg(not(target_os = "android"))]
pub const MAX_ACTIVE_TILES: usize = 512;
pub const MAX_SEGMENTS: usize = 8192;
pub const CACHE_VERSION: u32 = 0xb;
pub const NO_TILE: u16 = 0xFFFF;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MarkerSegmentInfo {
    pub file_offset: u32,
    pub tile: u16,
    pub count: u16,
}

impl MarkerSegmentInfo {
    pub fn new(file_offset: u32, tile: i32) -> Self {
        MarkerSegmentInfo { file_offset, tile: tile as u16, count: 0 }
    }
    pub fn is_tile_segment(&self) -> bool {
        self.tile != NO_TILE
    }
}

pub struct RasterTileCache {
    pub dirty: bool,
    pub serial: u32,
    pub tiles: AllocatedGrid<RasterTile>,
    pub tile_size: (u16, u16),
    pub overview: RasterBuffer,
    pub size: RasterLocation,
    pub overview_size_fine: RasterLocation,
    pub bounds: GeoBounds,
    pub segments: Vec<MarkerSegmentInfo>,
    pub request_tiles: Vec<u16>,
}

fn amin(a: Angle, b: Angle) -> Angle {
    if b < a { b } else { a }
}
fn amax(a: Angle, b: Angle) -> Angle {
    if a < b { b } else { a }
}

impl Default for RasterTileCache {
    fn default() -> Self {
        Self::new()
    }
}

impl RasterTileCache {
    pub fn new() -> Self {
        let mut c = RasterTileCache {
            dirty: false,
            serial: 0,
            tiles: AllocatedGrid::new(),
            tile_size: (0, 0),
            overview: RasterBuffer::new(),
            size: RasterLocation::new(0, 0),
            overview_size_fine: RasterLocation::new(0, 0),
            bounds: GeoBounds::new_default(),
            segments: Vec::new(),
            request_tiles: Vec::new(),
        };
        c.reset();
        c
    }

    pub fn set_bounds(&mut self, b: GeoBounds) {
        assert!(b.is_valid());
        self.bounds = b;
    }

    pub fn is_dirty(&self) -> bool {
        self.dirty
    }
    pub fn is_valid(&self) -> bool {
        self.bounds.is_valid()
    }
    pub fn get_serial(&self) -> u32 {
        self.serial
    }
    pub fn get_bounds(&self) -> &GeoBounds {
        assert!(self.bounds.is_valid());
        &self.bounds
    }
    pub fn get_size(&self) -> RasterLocation {
        self.size
    }
    pub fn get_fine_size(&self) -> RasterLocation {
        self.size.shl(SUBPIXEL_BITS)
    }
    pub fn get_fine_tile_size(&self) -> RasterLocation {
        RasterLocation::new(
            (self.tile_size.0 as u32) << SUBPIXEL_BITS,
            (self.tile_size.1 as u32) << SUBPIXEL_BITS,
        )
    }
    pub fn is_inside(&self, p: RasterLocation) -> bool {
        p.x < self.size.x && p.y < self.size.y
    }
    pub fn get_max_elevation(&self) -> TerrainHeight {
        self.overview.get_maximum()
    }

    pub fn reset(&mut self) {
        self.size = RasterLocation::new(0, 0);
        self.bounds.set_invalid();
        self.segments.clear();
        self.overview.reset();
        let n = self.tiles.get_size();
        for i in 0..n {
            self.tiles.get_linear_mut(i).unload();
        }
    }

    pub fn find_marker_segment(&self, file_offset: u32) -> Option<&MarkerSegmentInfo> {
        self.segments.iter().find(|s| s.file_offset >= file_offset)
    }

    /// Ersatz für den Loader: hängt ein Segment an (`segments.append()`).
    pub fn append_segment(&mut self, s: MarkerSegmentInfo) {
        assert!(self.segments.len() < MAX_SEGMENTS);
        self.segments.push(s);
    }

    pub fn start_tile(&mut self, index: u32) {
        if let Some(last) = self.segments.last_mut()
            && !last.is_tile_segment() {
                last.tile = index as u16;
            }
    }

    pub fn set_size(&mut self, size: RasterLocation, tile_size: (u16, u16), n_tiles: RasterLocation) {
        self.size = size;
        self.tile_size = tile_size;
        self.overview
            .resize(RasterLocation::new(to_overview_ceil(size.x), to_overview_ceil(size.y)));
        self.overview_size_fine = size.shl(SUBPIXEL_BITS);
        self.tiles.grow_discard(n_tiles.x, n_tiles.y);
    }

    pub fn set_lat_lon_bounds(&mut self, lon_min: f64, lon_max: f64, lat_min: f64, lat_max: f64) {
        let lon_min = Angle::degrees(lon_min);
        let lon_max = Angle::degrees(lon_max);
        let lat_min = Angle::degrees(lat_min);
        let lat_max = Angle::degrees(lat_max);
        self.bounds = GeoBounds::from_nw_se(
            GeoPoint::new(amin(lon_min, lon_max), amax(lat_min, lat_max)),
            GeoPoint::new(amax(lon_min, lon_max), amin(lat_min, lat_max)),
        );
    }

    pub fn put_overview_tile(
        &mut self,
        index: u32,
        start: RasterLocation,
        end: RasterLocation,
        m: &HeightMatrixIn,
    ) {
        self.tiles.get_linear_mut(index as usize).set(start, end);
        let ov = self.overview.get_size();
        let dest_pitch = ov.x;
        let mut start = start;
        start.x = to_overview(start.x);
        start.y = to_overview(start.y);
        if start.x >= ov.x || start.y >= ov.y {
            return;
        }
        let mut width = to_overview_ceil(m.numcols);
        if start.x.wrapping_add(width) > ov.x {
            width = ov.x - start.x;
        }
        let mut height = to_overview_ceil(m.numrows);
        if start.y.wrapping_add(height) > ov.y {
            height = ov.y - start.y;
        }
        let skip = 1usize << OVERVIEW_BITS;
        let dest = start.y.wrapping_mul(dest_pitch).wrapping_add(start.x) as usize;
        let (width, height) = (width as usize, height as usize);
        if width == 0 || height == 0 {
            return;
        }
        // tempo2: Zielzeilen als Slices (pitch = ov.x > 0), Quelle mit step_by; Prüfungen wie die
        // Einzelindizes des Originals (zu kurze Matrix/zu kleiner Puffer: Panik)
        assert!((height - 1) * skip < m.rows.len());
        let raw = &mut self.overview.data.raw_mut()[dest..];
        assert!(raw.len() >= (height - 1) * dest_pitch as usize + width);
        for (r, drow) in raw.chunks_mut(dest_pitch as usize).take(height).enumerate() {
            let src = &m.rows[r * skip];
            assert!((width - 1) * skip < src.len());
            for (d, &sv) in drow[..width].iter_mut().zip(src.iter().step_by(skip)) {
                *d = TerrainHeight::new(sv as i16);
            }
        }
    }

    pub fn put_tile_data(&mut self, index: u32, m: &HeightMatrixIn) {
        let tile = self.tiles.get_linear_mut(index as usize);
        if !tile.is_requested() {
            return;
        }
        tile.copy_from(m);
    }

    pub fn poll_tiles(&mut self, p: SignedRasterLocation, radius: u32) -> bool {
        let radius = radius.wrapping_add(256);
        let max_activate: u32 = if MAX_ACTIVE_TILES > 32 { 16 } else { (MAX_ACTIVE_TILES / 2) as u32 };

        self.request_tiles.clear();
        let mut i = (self.tiles.get_size() as i64 - 1) as i32;
        while i >= 0 && self.request_tiles.len() < MAX_RTC_TILES {
            if self.tiles.get_linear_mut(i as usize).visibility_changed(p, radius) {
                self.request_tiles.push(i as u16);
            }
            i -= 1;
        }

        if self.request_tiles.len() > MAX_ACTIVE_TILES {
            {
                let tiles = &self.tiles;
                sort_by(&mut self.request_tiles[..], |&a, &b| {
                    (tiles.get_linear(a as usize).distance as i32)
                        < (tiles.get_linear(b as usize).distance as i32)
                });
            }
            for k in MAX_ACTIVE_TILES..self.request_tiles.len() {
                let idx = self.request_tiles[k] as usize;
                self.tiles.get_linear_mut(idx).unload();
            }
            self.request_tiles.truncate(MAX_ACTIVE_TILES);
        }

        self.dirty = false;
        let mut num_activate = 0u32;
        for k in 0..self.request_tiles.len() {
            let idx = self.request_tiles[k] as usize;
            let tile = self.tiles.get_linear_mut(idx);
            if tile.is_loaded() {
                continue;
            }
            num_activate += 1;
            if num_activate <= max_activate {
                tile.set_request();
            } else {
                self.dirty = true;
            }
        }
        num_activate > 0
    }

    pub fn finish_tile_update(&mut self) {
        for k in 0..self.request_tiles.len() {
            let idx = self.request_tiles[k] as usize;
            let tile = self.tiles.get_linear_mut(idx);
            if tile.is_requested() && !tile.is_loaded() {
                tile.clear();
            }
        }
        self.serial = self.serial.wrapping_add(1);
    }

    pub fn get_height(&self, p: RasterLocation) -> TerrainHeight {
        if p.x >= self.size.x || p.y >= self.size.y {
            return TerrainHeight::INVALID;
        }
        let tile = self
            .tiles
            .get(p.x / self.tile_size.0 as u32, p.y / self.tile_size.1 as u32);
        if tile.is_loaded() {
            return tile.get_height(p);
        }
        self.overview.get_interpolated(p.shl(SUBPIXEL_BITS - OVERVIEW_BITS))
    }

    pub fn get_interpolated_height(&self, l: RasterLocation) -> TerrainHeight {
        if l.x >= self.overview_size_fine.x || l.y >= self.overview_size_fine.y {
            return TerrainHeight::INVALID;
        }
        let (px, ix) = calc_subpixel(l.x);
        let (py, iy) = calc_subpixel(l.y);
        let tile = self
            .tiles
            .get(px / self.tile_size.0 as u32, py / self.tile_size.1 as u32);
        if tile.is_loaded() {
            return tile.get_interpolated_height(px, py, ix, iy);
        }
        self.overview
            .get_interpolated(RasterLocation::new(to_overview(l.x), to_overview(l.y)))
    }

    /// Cache-Datei als Bytes (little endian), wie `SaveCache`.
    #[allow(clippy::needless_range_loop)] // bitgleich zu C++: Indexschleife wie Original
    pub fn save_cache(&self) -> Result<Vec<u8>, CacheError> {
        if !self.is_valid() {
            return Err(CacheError("Terrain invalid".to_string()));
        }
        assert!(self.bounds.is_valid());
        let mut out: Vec<u8> = Vec::new();
        let mut header = [0u8; 64];
        header[0..4].copy_from_slice(&CACHE_VERSION.to_le_bytes());
        header[4..8].copy_from_slice(&self.size.x.to_le_bytes());
        header[8..12].copy_from_slice(&self.size.y.to_le_bytes());
        header[12..14].copy_from_slice(&self.tile_size.0.to_le_bytes());
        header[14..16].copy_from_slice(&self.tile_size.1.to_le_bytes());
        header[16..20].copy_from_slice(&self.tiles.get_width().to_le_bytes());
        header[20..24].copy_from_slice(&self.tiles.get_height().to_le_bytes());
        header[24..28].copy_from_slice(&(self.segments.len() as u32).to_le_bytes());
        let b = &self.bounds;
        header[32..40].copy_from_slice(&b.get_west().native_value().to_le_bytes());
        header[40..48].copy_from_slice(&b.get_east().native_value().to_le_bytes());
        header[48..56].copy_from_slice(&b.get_south().native_value().to_le_bytes());
        header[56..64].copy_from_slice(&b.get_north().native_value().to_le_bytes());
        out.extend_from_slice(&header);
        for s in &self.segments {
            out.extend_from_slice(&s.file_offset.to_le_bytes());
            out.extend_from_slice(&s.tile.to_le_bytes());
            out.extend_from_slice(&s.count.to_le_bytes());
        }
        for i in 0..self.tiles.get_size() {
            let tile = self.tiles.get_linear(i);
            if tile.is_defined() {
                out.extend_from_slice(&(i as u32).to_le_bytes());
                tile.save_cache(&mut out);
            }
        }
        out.extend_from_slice(&u32::MAX.to_le_bytes());
        let n = self.overview.get_size();
        let area = n.x as usize * n.y as usize;
        let raw = self.overview.data.raw();
        for k in 0..area {
            out.extend_from_slice(&raw[k].get_value().to_le_bytes());
        }
        Ok(out)
    }

    /// `LoadCache`: bei Fehlern bleibt der Teilzustand bestehen.
    pub fn load_cache(&mut self, r: &mut ByteReader) -> Result<(), CacheError> {
        self.reset();
        let h = r.read_full(64)?;
        let u32at = |i: usize| u32::from_le_bytes([h[i], h[i + 1], h[i + 2], h[i + 3]]);
        let u16at = |i: usize| u16::from_le_bytes([h[i], h[i + 1]]);
        let f64at = |i: usize| {
            f64::from_le_bytes([h[i], h[i + 1], h[i + 2], h[i + 3], h[i + 4], h[i + 5], h[i + 6], h[i + 7]])
        };
        let version = u32at(0);
        let size = RasterLocation::new(u32at(4), u32at(8));
        let tile_size = (u16at(12), u16at(14));
        let n_tiles = RasterLocation::new(u32at(16), u32at(20));
        let num_seg = u32at(24);
        let west = f64at(32);
        let east = f64at(40);
        let south = f64at(48);
        let north = f64at(56);
        let hb = GeoBounds::from_angles(
            Angle::native(north),
            Angle::native(east),
            Angle::native(south),
            Angle::native(west),
        );
        if version != CACHE_VERSION
            || size.x < 1024
            || size.x > 1024 * 1024
            || size.y < 1024
            || size.y > 1024 * 1024
            || tile_size.0 < 16
            || tile_size.0 > 16 * 1024
            || tile_size.1 < 16
            || tile_size.1 > 16 * 1024
            || n_tiles.x < 1
            || n_tiles.x > 1024
            || n_tiles.y < 1
            || n_tiles.y > 1024
            || num_seg < 4
            || num_seg as usize > MAX_SEGMENTS
            || hb.is_empty()
        {
            return Err(CacheError("Malformed terrain cache header".to_string()));
        }
        self.set_size(size, tile_size, n_tiles);
        self.bounds = hb;
        if !self.bounds.is_valid() {
            return Err(CacheError("Malformed terrain cache bounds".to_string()));
        }
        for _ in 0..num_seg {
            let b = r.read_full(8)?;
            self.segments.push(MarkerSegmentInfo {
                file_offset: u32::from_le_bytes([b[0], b[1], b[2], b[3]]),
                tile: u16::from_le_bytes([b[4], b[5]]),
                count: u16::from_le_bytes([b[6], b[7]]),
            });
        }
        loop {
            let i = r.read_u32()?;
            if i == u32::MAX {
                break;
            }
            if i as usize >= self.tiles.get_size() {
                return Err(CacheError("Bad tile index".to_string()));
            }
            self.tiles.get_linear_mut(i as usize).load_cache(r)?;
        }
        let o = self.overview.get_size();
        let area = o.x as usize * o.y as usize;
        let nbytes = area * 2;
        let avail = r.remaining().min(nbytes);
        let data = r.read_full(avail)?;
        let raw = self.overview.data.raw_mut();
        for (k, chunk) in data.chunks(2).enumerate() {
            let old = raw[k].get_value() as u16;
            let v = if chunk.len() == 2 {
                u16::from_le_bytes([chunk[0], chunk[1]])
            } else {
                (old & 0xFF00) | chunk[0] as u16
            };
            raw[k] = TerrainHeight::new(v as i16);
        }
        if avail < nbytes {
            return Err(CacheError("Premature end of file".to_string()));
        }
        Ok(())
    }
}
