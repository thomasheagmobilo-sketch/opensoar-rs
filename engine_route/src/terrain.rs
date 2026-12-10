// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Gelände-Schnittstelle der Route-Module. Übersetzt aus Terrain/RasterMap.cpp (FirstIntersection, GroundIntersection,
// GetHeight), Terrain/Intersection.cpp (RasterTileCache::FirstIntersection/GroundIntersection/GetFieldDirect),
// Terrain/RasterProjection.hpp, Terrain/RasterBuffer.cpp (GetInterpolated), Terrain/RasterTile.cpp (GetHeight).
// Der Terrain-Port (w9a) liefert später die echte RasterMap; dann implementiert diese nur den Trait RouteTerrain.
// Hier: SyntheticRasterMap = RasterMap mit synthetisch gefüllten Kacheln (Gegenstück im C++-Treiber: echte RasterMap).
use engine_airspace::airspaces_terrain::TerrainHeight;
use geo_core::{GeoBounds, GeoPoint};
use math_core::Angle;

/// RasterMap::Intersection
#[derive(Clone, Copy, Debug)]
pub struct RouteIntersection {
    pub location: GeoPoint,
    pub height: i32,
}

impl RouteIntersection {
    pub fn is_valid(&self) -> bool {
        self.location.is_valid()
    }
    pub fn invalid() -> Self {
        Self { location: GeoPoint::invalid(), height: 0 }
    }
}

/// Methoden von RasterMap, die Engine/Route benutzt.
pub trait RouteTerrain {
    fn is_defined(&self) -> bool;
    fn get_height(&self, location: &GeoPoint) -> TerrainHeight;
    #[allow(clippy::too_many_arguments)] // API 1:1 zu C++-Signatur
    fn first_intersection(
        &self, origin: &GeoPoint, h_origin: i32, destination: &GeoPoint, h_destination: i32,
        h_virt: i32, h_ceiling: i32, h_safety: i32,
    ) -> RouteIntersection;
    fn ground_intersection(
        &self, origin: &GeoPoint, h_origin: i32, h_glide: i32, destination: &GeoPoint, height_floor: i32,
    ) -> GeoPoint;
}

const RASTER_SLOPE_FACT: u32 = 12;
const INTERSECT_BITS: u32 = 7;
const OVERVIEW_BITS: u32 = 4;
const SUBPIXEL_BITS: u32 = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct SLoc {
    x: i32,
    y: i32,
}

/// Synthetische Höhenfunktion (reine Ganzzahlrechnung, identisch im C++-Treiber). mode: Bit0 ungültige Punkte, Bit1 Wasser, Bit2 radiale Kämme (covf).
pub fn synthetic_height(x: i64, y: i64, mode: u32) -> i16 {
    fn tri(a: i64, p: i64) -> i64 {
        ((a % (2 * p)) + 2 * p) % (2 * p) - p
    }
    if mode & 1 != 0 && (((x / 6) * 7 + (y / 6) * 3) % 53 + 53) % 53 == 0 {
        return -32768;
    }
    if mode & 2 != 0 && (((x / 5) + (y / 9) * 2) % 31 + 31) % 31 == 0 {
        return -30500;
    }
    if mode & 4 != 0 {
        // covf: radiale Kaemme um (64,64), Bit 3-6 Sektorbreite, Bit 7-10 Kammhoehe, Bit 11-12 Terrassenstufe, Bit 13 + 14-18 Randwall (identisch im C++-Treiber)
        let dx = x - 64;
        let dy = y - 64;
        let m = dx.abs() + dy.abs() + 1;
        let q = if dx >= 0 { 64 + (dy * 64) / m } else { 192 - (dy * 64) / m };
        let sec = 1 + ((mode >> 3) & 15) as i64;
        let ridge = if (q / sec) % 2 == 0 { 0 } else { 200 * (1 + ((mode >> 7) & 15) as i64) };
        let mut terr = (m / 8) * [30, 10, 60, 0][((mode >> 11) & 3) as usize];
        if mode & 8192 != 0 && m > 6 + 2 * ((mode >> 14) & 31) as i64 {
            terr += 3500;
        }
        return (100 + ridge + terr).min(30000) as i16;
    }
    let h = 200 + tri(x + y / 2, 40).abs() * 12 + tri(y - x / 3, 25).abs() * 10 + tri(x * 2 + y * 3, 90).abs() * 3;
    h as i16
}

pub struct SyntheticRasterMap {
    size: (u32, u32),
    tile_size: (u32, u32),
    n_tiles: (u32, u32),
    loaded: Vec<bool>,
    tiles: Vec<Vec<i16>>,
    overview: Vec<i16>,
    overview_size: (u32, u32),
    bounds: GeoBounds,
    left: i32,
    top: i32,
    x_scale: f64,
    y_scale: f64,
}

impl SyntheticRasterMap {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        size: (u32, u32), tile_size: (u32, u32), loaded_mask: u32, mode: u32,
        lon_min: f64, lon_max: f64, lat_min: f64, lat_max: f64,
    ) -> Self {
        let n_tiles = (size.0 / tile_size.0, size.1 / tile_size.1);
        let overview_size = ((size.0 + 15) >> OVERVIEW_BITS, (size.1 + 15) >> OVERVIEW_BITS);
        let mut loaded = Vec::new();
        let mut tiles = Vec::new();
        for ty in 0..n_tiles.1 {
            for tx in 0..n_tiles.0 {
                let i = ty * n_tiles.0 + tx;
                // C++: (mask >> idx) & 1 mit idx >= 32 ist UB; arm64 (lsr) nimmt die Schiebezahl modulo 32
                let l = loaded_mask.wrapping_shr(i) & 1 != 0;
                loaded.push(l);
                let mut d = Vec::new();
                if l {
                    for y in 0..tile_size.1 {
                        for x in 0..tile_size.0 {
                            d.push(synthetic_height((tx * tile_size.0 + x) as i64, (ty * tile_size.1 + y) as i64, mode));
                        }
                    }
                }
                tiles.push(d);
            }
        }
        let mut overview = Vec::new();
        for oy in 0..overview_size.1 {
            for ox in 0..overview_size.0 {
                let fx = ((ox << OVERVIEW_BITS).min(size.0 - 1)) as i64;
                let fy = ((oy << OVERVIEW_BITS).min(size.1 - 1)) as i64;
                overview.push(synthetic_height(fx, fy, mode));
            }
        }
        // RasterTileCache::SetLatLonBounds (Eingabe in Grad)
        let lon_a = Angle::degrees(lon_min);
        let lon_b = Angle::degrees(lon_max);
        let lat_a = Angle::degrees(lat_min);
        let lat_b = Angle::degrees(lat_max);
        let (west, east) = (if lon_b < lon_a { lon_b } else { lon_a }, if lon_a < lon_b { lon_b } else { lon_a });
        let north = if lat_a < lat_b { lat_b } else { lat_a };
        let south = if lat_b < lat_a { lat_b } else { lat_a };
        let bounds = GeoBounds::from_nw_se(GeoPoint::new(west, north), GeoPoint::new(east, south));
        // RasterProjection::Set(bounds, fine_size)
        let fine = ((size.0 << SUBPIXEL_BITS) as f64, (size.1 << SUBPIXEL_BITS) as f64);
        let x_scale = fine.0 / bounds.get_width().native_value();
        let y_scale = fine.1 / bounds.get_height().native_value();
        let left = (bounds.get_west().native_value() * x_scale) as i32;
        let top = (bounds.get_north().native_value() * y_scale) as i32;
        Self { size, tile_size, n_tiles, loaded, tiles, overview, overview_size, bounds, left, top, x_scale, y_scale }
    }

    pub fn get_bounds(&self) -> GeoBounds {
        self.bounds
    }

    fn project_fine(&self, p: &GeoPoint) -> SLoc {
        SLoc {
            x: ((p.longitude.native_value() * self.x_scale) as i32).wrapping_sub(self.left),
            y: self.top.wrapping_sub((p.latitude.native_value() * self.y_scale) as i32),
        }
    }

    fn project_coarse(&self, p: &GeoPoint) -> SLoc {
        let f = self.project_fine(p);
        SLoc { x: f.x >> SUBPIXEL_BITS, y: f.y >> SUBPIXEL_BITS }
    }

    fn project_coarse_round(&self, p: &GeoPoint) -> SLoc {
        let f = self.project_fine(p);
        let r = 1i32 << (SUBPIXEL_BITS - 1);
        SLoc { x: f.x.wrapping_add(r) >> SUBPIXEL_BITS, y: f.y.wrapping_add(r) >> SUBPIXEL_BITS }
    }

    fn unproject_coarse(&self, c: SLoc) -> GeoPoint {
        let x = c.x << SUBPIXEL_BITS;
        let y = c.y << SUBPIXEL_BITS;
        GeoPoint::new(
            Angle::native((x.wrapping_add(self.left)) as f64 / self.x_scale),
            Angle::native((self.top.wrapping_sub(y)) as f64 / self.y_scale),
        )
    }

    fn is_inside(&self, p: (u32, u32)) -> bool {
        p.0 < self.size.0 && p.1 < self.size.1
    }

    fn tile_index(&self, p: (u32, u32)) -> usize {
        ((p.1 / self.tile_size.1) * self.n_tiles.0 + p.0 / self.tile_size.0) as usize
    }

    fn tile_height(&self, p: (u32, u32)) -> TerrainHeight {
        let i = self.tile_index(p);
        let lx = p.0 - (p.0 / self.tile_size.0) * self.tile_size.0;
        let ly = p.1 - (p.1 / self.tile_size.1) * self.tile_size.1;
        TerrainHeight::new(self.tiles[i][(ly * self.tile_size.0 + lx) as usize])
    }

    fn overview_at(&self, x: u32, y: u32) -> TerrainHeight {
        TerrainHeight::new(self.overview[(y * self.overview_size.0 + x) as usize])
    }

    /// RasterBuffer::GetInterpolated(lx, ly, ix, iy) auf dem Übersichtspuffer
    fn overview_interpolated(&self, lx: u32, ly: u32, ix: u32, iy: u32) -> TerrainHeight {
        let w = self.overview_size.0;
        let dx = if lx == w - 1 { 0 } else { 1 };
        let dy = if ly == self.overview_size.1 - 1 { 0 } else { w };
        let base = (ly * w + lx) as usize;
        let at = |o: u32| TerrainHeight::new(self.overview[base + o as usize]);
        let tm = at(0);
        let (a, b, c, d) = (at(dx), at(dy), at(dx + dy), tm);
        if tm.is_special() || a.is_special() || b.is_special() || c.is_special() {
            return d;
        }
        let kx = 0x100 - ix;
        let ky = 0x100 - iy;
        let v = (tm.get_value() as i32 as u32).wrapping_mul(kx).wrapping_mul(ky)
            .wrapping_add((a.get_value() as i32 as u32).wrapping_mul(ix).wrapping_mul(ky))
            .wrapping_add((b.get_value() as i32 as u32).wrapping_mul(kx).wrapping_mul(iy))
            .wrapping_add((c.get_value() as i32 as u32).wrapping_mul(ix).wrapping_mul(iy));
        TerrainHeight::new((v >> 16) as i16)
    }

    fn overview_get_interpolated(&self, p: (u32, u32)) -> TerrainHeight {
        let (px, ix) = (p.0 >> SUBPIXEL_BITS, p.0 & 0xff);
        if px >= self.overview_size.0 {
            return TerrainHeight::new(TerrainHeight::INVALID);
        }
        let (py, iy) = (p.1 >> SUBPIXEL_BITS, p.1 & 0xff);
        if py >= self.overview_size.1 {
            return TerrainHeight::new(TerrainHeight::INVALID);
        }
        self.overview_interpolated(px, py, ix, iy)
    }

    /// RasterTileCache::GetHeight
    fn cache_get_height(&self, p: (u32, u32)) -> TerrainHeight {
        if p.0 >= self.size.0 || p.1 >= self.size.1 {
            return TerrainHeight::new(TerrainHeight::INVALID);
        }
        if self.loaded[self.tile_index(p)] {
            return self.tile_height(p);
        }
        self.overview_get_interpolated((p.0 << (SUBPIXEL_BITS - OVERVIEW_BITS), p.1 << (SUBPIXEL_BITS - OVERVIEW_BITS)))
    }

    /// RasterTileCache::GetFieldDirect
    fn get_field_direct(&self, p: (u32, u32)) -> (TerrainHeight, bool) {
        if self.loaded[self.tile_index(p)] {
            return (self.tile_height(p), true);
        }
        let mut po = (p.0 >> OVERVIEW_BITS, p.1 >> OVERVIEW_BITS);
        if po.0 == self.overview_size.0 {
            po.0 -= 1;
        }
        if po.1 == self.overview_size.1 {
            po.1 -= 1;
        }
        (self.overview_at(po.0, po.1), false)
    }

    /// RasterTileCache::FirstIntersection (Intersection.cpp)
    #[allow(clippy::too_many_arguments)]
    fn cache_first_intersection(
        &self, origin: SLoc, destination: SLoc, mut h_origin: i32, mut h_dest: i32, slope_fact: i32,
        h_ceiling: i32, h_safety: i32, can_climb: bool,
    ) -> Option<(SLoc, i32)> {
        let mut location = origin;
        let uloc = |l: SLoc| (l.x as u32, l.y as u32);
        if !self.is_inside(uloc(location)) {
            return None;
        }
        let h_origin2 = self.get_field_direct(uloc(location)).0;
        if h_origin2.is_invalid() {
            return Some((location, h_origin));
        }
        if !h_origin2.is_special() {
            h_origin = h_origin.max(h_origin2.get_value() as i32);
        }
        h_dest = h_dest.max(h_origin);
        let dx = (destination.x.wrapping_sub(origin.x)).wrapping_abs();
        let dy = (destination.y.wrapping_sub(origin.y)).wrapping_abs();
        let mut err = dx - dy;
        let sx = if origin.x < destination.x { 1 } else { -1 };
        let sy = if origin.y < destination.y { 1 } else { -1 };
        let max_steps = dx + dy;
        let step_fine = 1.max(max_steps >> INTERSECT_BITS);
        let step_coarse = (1 << OVERVIEW_BITS).max(step_fine);
        let intersect_steps = 32;
        let mut step_counter: u32 = 0;
        let mut total_steps: i32 = 0;
        let mut intersect_counter: i32 = 0;
        if h_origin > h_ceiling {
            return Some((location, h_origin));
        }
        let mut last_clear_location = location;
        let mut last_clear_h = h_origin;
        loop {
            if step_counter == 0 {
                if !self.is_inside(uloc(location)) {
                    break;
                }
                let fd = self.get_field_direct(uloc(location));
                if fd.0.is_invalid() {
                    break;
                }
                // C++: int (signed; arm64 rechnet modulo 2^32)
                let h_terrain = (fd.0.get_value_or0() as i32).wrapping_add(h_safety);
                step_counter = (if fd.1 { step_fine } else { step_coarse }) as u32;
                let dh = total_steps.wrapping_mul(slope_fact) >> RASTER_SLOPE_FACT;
                let mut h_int = dh.wrapping_add(h_origin);
                if can_climb {
                    h_int = h_int.min(h_dest);
                }
                let this_intersecting = h_int < h_terrain;
                if this_intersecting {
                    intersect_counter = 1;
                    let h_jump = h_terrain.wrapping_sub(h_int);
                    h_origin = h_origin.wrapping_add(h_jump);
                    if can_climb {
                        if h_terrain > h_dest {
                            h_dest = h_terrain;
                        }
                    } else {
                        h_dest = h_dest.wrapping_add(h_jump);
                    }
                    h_int = h_terrain;
                }
                if h_int > h_ceiling {
                    return Some((last_clear_location, last_clear_h));
                }
                if !this_intersecting {
                    if intersect_counter != 0 {
                        intersect_counter += step_counter as i32;
                        if intersect_counter >= intersect_steps {
                            return Some((location, h_int));
                        }
                    } else {
                        last_clear_location = location;
                        last_clear_h = h_int;
                    }
                }
            }
            if intersect_counter == 0 && total_steps == max_steps {
                return None;
            }
            let e2 = 2 * err;
            if e2 > -dy {
                err -= dy;
                location.x += sx;
                step_counter = step_counter.saturating_sub(1);
                total_steps += 1;
            }
            if e2 < dx {
                err += dx;
                location.y += sy;
                step_counter = step_counter.saturating_sub(1);
                total_steps += 1;
            }
        }
        if intersect_counter != 0 {
            return Some((last_clear_location, last_clear_h));
        }
        None
    }

    /// RasterTileCache::GroundIntersection (Intersection.cpp, rekursiv)
    fn cache_ground_intersection(
        &self, origin: SLoc, destination: SLoc, h_origin: i32, slope_fact: i32, height_floor: i32,
    ) -> SLoc {
        let mut location = origin;
        let uloc = |l: SLoc| (l.x as u32, l.y as u32);
        if !self.is_inside(uloc(location)) {
            return SLoc { x: -1, y: -1 };
        }
        let dx = (destination.x.wrapping_sub(origin.x)).wrapping_abs();
        let dy = (destination.y.wrapping_sub(origin.y)).wrapping_abs();
        let mut err = dx - dy;
        let sx = if origin.x < destination.x { 1 } else { -1 };
        let sy = if origin.y < destination.y { 1 } else { -1 };
        let max_steps = dx + dy;
        let refine_step = max_steps >> 5;
        let step_fine = 1.max(refine_step);
        let step_coarse = (1 << OVERVIEW_BITS).max(step_fine);
        let mut step_counter: u32 = 0;
        let mut total_steps: i32 = 0;
        let mut last_clear_location = location;
        let mut last_clear_h = h_origin;
        loop {
            if step_counter == 0 {
                if !self.is_inside(uloc(location)) {
                    break;
                }
                let fd = self.get_field_direct(uloc(location));
                if fd.0.is_invalid() {
                    break;
                }
                let h_terrain = fd.0.get_value_or0() as i32;
                step_counter = (if fd.1 { step_fine } else { step_coarse }) as u32;
                let dh = total_steps.wrapping_mul(slope_fact) >> RASTER_SLOPE_FACT;
                let h_int = h_origin - dh;
                if h_int < h_terrain.max(height_floor) {
                    if refine_step < 3 {
                        return last_clear_location;
                    }
                    return self.cache_ground_intersection(last_clear_location, location, last_clear_h, slope_fact, height_floor);
                }
                if h_int <= 0 {
                    break;
                }
                last_clear_location = location;
                last_clear_h = h_int;
            }
            if total_steps > max_steps {
                break;
            }
            let e2 = 2 * err;
            if e2 > -dy {
                err -= dy;
                location.x += sx;
                step_counter = step_counter.saturating_sub(1);
                total_steps += 1;
            }
            if e2 < dx {
                err += dx;
                location.y += sy;
                step_counter = step_counter.saturating_sub(1);
                total_steps += 1;
            }
        }
        SLoc { x: -1, y: -1 }
    }
}

impl RouteTerrain for SyntheticRasterMap {
    fn is_defined(&self) -> bool {
        self.bounds.is_valid()
    }

    fn get_height(&self, location: &GeoPoint) -> TerrainHeight {
        let pt = self.project_coarse(location);
        self.cache_get_height((pt.x as u32, pt.y as u32))
    }

    fn first_intersection(
        &self, origin: &GeoPoint, h_origin: i32, destination: &GeoPoint, h_destination: i32,
        h_virt: i32, h_ceiling: i32, h_safety: i32,
    ) -> RouteIntersection {
        let c_origin = self.project_coarse_round(origin);
        let c_destination = self.project_coarse_round(destination);
        let c_diff = c_origin.x.abs_diff(c_destination.x).wrapping_add(c_origin.y.abs_diff(c_destination.y)) as i32;
        let can_climb = h_destination < h_virt;
        if c_diff == 0 {
            return RouteIntersection::invalid();
        }
        let slope_fact = (h_virt << RASTER_SLOPE_FACT) / c_diff;
        let vh_origin = h_origin.max(h_destination - ((c_diff.wrapping_mul(slope_fact)) >> RASTER_SLOPE_FACT));
        let r = self.cache_first_intersection(c_origin, c_destination, vh_origin, h_destination, slope_fact, h_ceiling, h_safety, can_climb);
        match r {
            None => RouteIntersection::invalid(),
            Some((loc, h)) => {
                if loc == c_destination || h <= h_destination {
                    RouteIntersection::invalid()
                } else {
                    RouteIntersection { location: self.unproject_coarse(loc), height: h }
                }
            }
        }
    }

    fn ground_intersection(
        &self, origin: &GeoPoint, h_origin: i32, h_glide: i32, destination: &GeoPoint, height_floor: i32,
    ) -> GeoPoint {
        let c_origin = self.project_coarse_round(origin);
        let c_destination = self.project_coarse_round(destination);
        let c_diff = c_origin.x.abs_diff(c_destination.x).wrapping_add(c_origin.y.abs_diff(c_destination.y)) as i32;
        if c_diff == 0 {
            return GeoPoint::invalid();
        }
        let slope_fact = (h_glide << RASTER_SLOPE_FACT) / c_diff;
        let c_int = self.cache_ground_intersection(c_origin, c_destination, h_origin, slope_fact, height_floor);
        if c_int.x < 0 {
            return GeoPoint::invalid();
        }
        self.unproject_coarse(c_int)
    }
}

#[cfg(test)]
mod tests_w20 {
    use super::*;

    /// Mehr als 32 Kacheln: Schiebezahl >= 32 wird modulo 32 genommen (wie arm64/C++), kein Panik
    /// mit overflow-checks (Differenzlauf w20).
    #[test]
    fn mehr_als_32_kacheln_schiebezahl_modulo() {
        let m = SyntheticRasterMap::new((40, 1), (1, 1), 1, 0, 8.0, 9.0, 50.0, 51.0);
        assert_eq!(m.loaded.len(), 40);
        assert!(m.loaded[0] && m.loaded[32]);
        assert!(!m.loaded[1] && !m.loaded[33]);
    }
}
