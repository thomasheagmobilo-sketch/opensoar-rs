// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! Intersection.cpp: Sichtlinien- und Bodenschnitt auf dem Kachel-Cache.

use crate::tile_cache::{RASTER_SLOPE_FACT, RasterTileCache};
use crate::types::{OVERVIEW_BITS, RasterLocation, SignedRasterLocation, TerrainHeight};

const INTERSECT_BITS: u32 = 7;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CacheIntersection {
    pub location: RasterLocation,
    pub height: i32,
}

impl RasterTileCache {
    /// `GetFieldDirect`: (Höhe, aus geladener Kachel?)
    pub fn get_field_direct(&self, p: RasterLocation) -> (TerrainHeight, bool) {
        assert!(p.x < self.size.x);
        assert!(p.y < self.size.y);
        let tile = self
            .tiles
            .get(p.x / self.tile_size.0 as u32, p.y / self.tile_size.1 as u32);
        if tile.is_loaded() {
            return (tile.get_height(p), true);
        }
        let mut po = p.shr(OVERVIEW_BITS);
        let ov = self.overview.get_size();
        assert!(po.x <= ov.x);
        assert!(po.y <= ov.y);
        if po.x == ov.x {
            po.x -= 1;
        }
        if po.y == ov.y {
            po.y -= 1;
        }
        (self.overview.get(po), false)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn first_intersection(
        &self,
        origin: SignedRasterLocation,
        destination: SignedRasterLocation,
        mut h_origin: i32,
        mut h_dest: i32,
        slope_fact: i32,
        h_ceiling: i32,
        h_safety: i32,
        can_climb: bool,
    ) -> Option<CacheIntersection> {
        let mut location = origin.to_unsigned();
        if !self.is_inside(location) {
            return None;
        }
        let h_origin2 = self.get_field_direct(location).0;
        if h_origin2.is_invalid() {
            return Some(CacheIntersection { location, height: h_origin });
        }
        if !h_origin2.is_special() {
            h_origin = h_origin.max(h_origin2.get_value() as i32);
        }
        h_dest = h_dest.max(h_origin);

        let dx = destination.x.wrapping_sub(origin.x).wrapping_abs();
        let dy = destination.y.wrapping_sub(origin.y).wrapping_abs();
        let mut err = dx.wrapping_sub(dy);
        let sx: i32 = if origin.x < destination.x { 1 } else { -1 };
        let sy: i32 = if origin.y < destination.y { 1 } else { -1 };
        let max_steps = dx.wrapping_add(dy);
        let step_fine = 1.max(max_steps >> INTERSECT_BITS);
        let step_coarse = (1i32 << OVERVIEW_BITS).max(step_fine);
        let intersect_steps = 32i32;
        let mut step_counter: u32 = 0;
        let mut total_steps: i32 = 0;
        let mut intersect_counter: i32 = 0;

        if h_origin > h_ceiling {
            return Some(CacheIntersection { location, height: h_origin });
        }
        let mut last_clear_location = location;
        let mut last_clear_h = h_origin;

        loop {
            if step_counter == 0 {
                if !self.is_inside(location) {
                    break;
                }
                let (fh, fine) = self.get_field_direct(location);
                if fh.is_invalid() {
                    break;
                }
                // C++: int (signed, UB bei Ueberlauf; arm64 rechnet modulo 2^32)
                let h_terrain = (fh.get_value_or_0() as i32).wrapping_add(h_safety);
                step_counter = (if fine { step_fine } else { step_coarse }) as u32;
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
                    return Some(CacheIntersection {
                        location: last_clear_location,
                        height: last_clear_h,
                    });
                }
                if !this_intersecting {
                    if intersect_counter != 0 {
                        intersect_counter += step_counter as i32;
                        if intersect_counter >= intersect_steps {
                            return Some(CacheIntersection { location, height: h_int });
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

            let e2 = err.wrapping_mul(2);
            if e2 > dy.wrapping_neg() {
                err = err.wrapping_sub(dy);
                location.x = location.x.wrapping_add(sx as u32);
                step_counter = step_counter.saturating_sub(1);
                total_steps += 1;
            }
            if e2 < dx {
                err = err.wrapping_add(dx);
                location.y = location.y.wrapping_add(sy as u32);
                step_counter = step_counter.saturating_sub(1);
                total_steps += 1;
            }
        }

        if intersect_counter != 0 {
            return Some(CacheIntersection { location: last_clear_location, height: last_clear_h });
        }
        None
    }

    pub fn ground_intersection(
        &self,
        origin: SignedRasterLocation,
        destination: SignedRasterLocation,
        h_origin: i32,
        slope_fact: i32,
        height_floor: i32,
    ) -> SignedRasterLocation {
        let mut location = origin.to_unsigned();
        if !self.is_inside(location) {
            return SignedRasterLocation::new(-1, -1);
        }
        let dx = destination.x.wrapping_sub(origin.x).wrapping_abs();
        let dy = destination.y.wrapping_sub(origin.y).wrapping_abs();
        let mut err = dx.wrapping_sub(dy);
        let sx: i32 = if origin.x < destination.x { 1 } else { -1 };
        let sy: i32 = if origin.y < destination.y { 1 } else { -1 };
        let max_steps = dx.wrapping_add(dy);
        let refine_step = max_steps >> 5;
        let step_fine = 1.max(refine_step);
        let step_coarse = (1i32 << OVERVIEW_BITS).max(step_fine);
        let mut step_counter: u32 = 0;
        let mut total_steps: i32 = 0;
        let mut last_clear_location = location;
        let mut last_clear_h = h_origin;

        loop {
            if step_counter == 0 {
                if !self.is_inside(location) {
                    break;
                }
                let (fh, fine) = self.get_field_direct(location);
                if fh.is_invalid() {
                    break;
                }
                let h_terrain = fh.get_value_or_0() as i32;
                step_counter = (if fine { step_fine } else { step_coarse }) as u32;
                let dh = total_steps.wrapping_mul(slope_fact) >> RASTER_SLOPE_FACT;
                let h_int = h_origin.wrapping_sub(dh);
                if h_int < h_terrain.max(height_floor) {
                    if refine_step < 3 {
                        return RasterLocation::new(last_clear_location.x, last_clear_location.y)
                            .to_signed();
                    }
                    return self.ground_intersection(
                        last_clear_location.to_signed(),
                        location.to_signed(),
                        last_clear_h,
                        slope_fact,
                        height_floor,
                    );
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
            let e2 = err.wrapping_mul(2);
            if e2 > dy.wrapping_neg() {
                err = err.wrapping_sub(dy);
                location.x = location.x.wrapping_add(sx as u32);
                step_counter = step_counter.saturating_sub(1);
                total_steps += 1;
            }
            if e2 < dx {
                err = err.wrapping_add(dx);
                location.y = location.y.wrapping_add(sy as u32);
                step_counter = step_counter.saturating_sub(1);
                total_steps += 1;
            }
        }
        SignedRasterLocation::new(-1, -1)
    }
}

#[cfg(test)]
mod tests_w20 {
    use super::*;

    /// Riesige Sicherheitshoehe: C++ rechnet int (arm64: modulo 2^32); mit overflow-checks darf das nicht
    /// paniken (Differenzlauf w20, drv_wege).
    #[test]
    fn riesige_sicherheitshoehe_laeuft_um() {
        let mut c = RasterTileCache::new();
        c.set_size(RasterLocation::new(64, 64), (32, 32), RasterLocation::new(2, 2));
        for h in c.overview.data.raw_mut().iter_mut() {
            *h = TerrainHeight::new(100);
        }
        let o = SignedRasterLocation { x: 1, y: 1 };
        let d = SignedRasterLocation { x: 40, y: 1 };
        // 100 + i32::MAX laeuft auf negativ um: kein Schnitt, Ende ohne Treffer
        assert_eq!(c.first_intersection(o, d, 0, 0, 0, i32::MAX, i32::MAX, false), None);
    }
}
