// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! RasterMap.hpp/.cpp (ohne Datei-/Zip-Laden: das ist RasterTerrain.cpp, NICHT übersetzt).

use crate::intersection::CacheIntersection;
use crate::projection::RasterProjection;
use crate::tile_cache::{RASTER_SLOPE_FACT, RasterTileCache};
use crate::types::{ByteReader, CacheError, TerrainHeight};
use geo_core::geo_bounds::GeoBounds;
use geo_core::geo_clip::GeoClip;
use geo_core::geo_point::GeoPoint;
use math_core::util::uround;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MapIntersection {
    pub location: GeoPoint,
    pub height: i32,
}

impl MapIntersection {
    pub fn invalid() -> Self {
        MapIntersection { location: GeoPoint::invalid(), height: 0 }
    }
}

pub struct RasterMap {
    pub projection: RasterProjection,
    pub cache: RasterTileCache,
}

impl Default for RasterMap {
    fn default() -> Self {
        Self::new()
    }
}

impl RasterMap {
    pub fn new() -> Self {
        RasterMap { projection: RasterProjection::new(), cache: RasterTileCache::new() }
    }

    pub fn update_projection(&mut self) {
        let fs = self.cache.get_fine_size();
        let b = *self.cache.get_bounds();
        self.projection.set(&b, fs.x, fs.y);
    }

    pub fn load_cache(&mut self, r: &mut ByteReader) -> Result<(), CacheError> {
        self.cache.load_cache(r)?;
        self.update_projection();
        Ok(())
    }

    pub fn is_defined(&self) -> bool {
        self.cache.is_valid()
    }
    pub fn get_bounds(&self) -> &GeoBounds {
        self.cache.get_bounds()
    }
    pub fn is_inside(&self, pt: &GeoPoint) -> bool {
        self.get_bounds().is_inside_point(*pt)
    }
    pub fn get_map_center(&self) -> GeoPoint {
        self.get_bounds().get_center()
    }
    pub fn is_dirty(&self) -> bool {
        self.cache.is_dirty()
    }
    pub fn get_serial(&self) -> u32 {
        self.cache.get_serial()
    }
    pub fn pixel_distance(&self, location: &GeoPoint, pixels: u32) -> f64 {
        self.projection.coarse_pixel_distance(location, pixels)
    }

    pub fn get_height(&self, location: &GeoPoint) -> TerrainHeight {
        let pt = self.projection.project_coarse(location);
        self.cache.get_height(pt.to_unsigned())
    }

    pub fn get_interpolated_height(&self, location: &GeoPoint) -> TerrainHeight {
        let pt = self.projection.project_fine(location);
        self.cache.get_interpolated_height(pt.to_unsigned())
    }

    pub fn scan_line(
        &self,
        start: &GeoPoint,
        end: &GeoPoint,
        buffer: &mut [TerrainHeight],
        size: u32,
        interpolate: bool,
    ) {
        assert!(size > 0);
        let invalid = TerrainHeight::INVALID;
        let n = size as usize;
        let total_distance = start.distance_s(end);
        if total_distance <= 0.0 {
            buffer[..n].fill(invalid);
            return;
        }
        let mut clipped_start = *start;
        let mut clipped_end = *end;
        let clip = GeoClip::new(*self.get_bounds());
        if !clip.clip_line(&mut clipped_start, &mut clipped_end) {
            buffer[..n].fill(invalid);
            return;
        }
        let clipped_start_distance = std_max(clipped_start.distance_s(start), 0.0);
        let clipped_end_distance = std_max(clipped_end.distance_s(start), 0.0);
        let clipped_start_offset = (size as f64 * clipped_start_distance / total_distance) as u32;
        let mut clipped_end_offset = uround(size as f64 * clipped_end_distance / total_distance);
        if clipped_end_offset > size {
            clipped_end_offset = size;
        }
        if clipped_start_offset.wrapping_add(2) > clipped_end_offset {
            buffer[..n].fill(invalid);
            return;
        }
        assert!(clipped_start_offset < size);
        assert!(clipped_end_offset <= size);
        buffer[..clipped_start_offset as usize].fill(invalid);
        buffer[clipped_end_offset as usize..n].fill(invalid);

        let fine_size = self.cache.get_fine_size();
        let mut rs = self.projection.project_fine(&clipped_start).to_unsigned();
        if rs.x >= fine_size.x {
            rs.x = fine_size.x - 1;
        }
        if rs.y >= fine_size.y {
            rs.y = fine_size.y - 1;
        }
        let mut re = self.projection.project_fine(&clipped_end).to_unsigned();
        if re.x >= fine_size.x {
            re.x = fine_size.x - 1;
        }
        if re.y >= fine_size.y {
            re.y = fine_size.y - 1;
        }
        self.cache.scan_line(
            rs,
            re,
            &mut buffer[clipped_start_offset as usize..],
            clipped_end_offset - clipped_start_offset,
            interpolate,
        );
    }

    #[allow(clippy::too_many_arguments)]
    pub fn first_intersection(
        &self,
        origin: &GeoPoint,
        h_origin: i32,
        destination: &GeoPoint,
        h_destination: i32,
        h_virt: i32,
        h_ceiling: i32,
        h_safety: i32,
    ) -> MapIntersection {
        let c_origin = self.projection.project_coarse_round(origin);
        let c_destination = self.projection.project_coarse_round(destination);
        let c_diff = c_origin.manhattan_distance(c_destination);
        let can_climb = h_destination < h_virt;
        if c_diff == 0 {
            return MapIntersection::invalid();
        }
        let slope_fact = (h_virt << RASTER_SLOPE_FACT) / c_diff;
        let vh_origin = h_origin.max(
            h_destination - (c_diff.wrapping_mul(slope_fact) >> RASTER_SLOPE_FACT),
        );
        let inter: Option<CacheIntersection> = self.cache.first_intersection(
            c_origin,
            c_destination,
            vh_origin,
            h_destination,
            slope_fact,
            h_ceiling,
            h_safety,
            can_climb,
        );
        match inter {
            Some(i)
                if i.location != c_destination.to_unsigned() && i.height > h_destination =>
            {
                MapIntersection {
                    location: self.projection.unproject_coarse(i.location.to_signed()),
                    height: i.height,
                }
            }
            _ => MapIntersection::invalid(),
        }
    }

    pub fn ground_intersection(
        &self,
        origin: &GeoPoint,
        h_origin: i32,
        h_glide: i32,
        destination: &GeoPoint,
        height_floor: i32,
    ) -> GeoPoint {
        let c_origin = self.projection.project_coarse_round(origin);
        let c_destination = self.projection.project_coarse_round(destination);
        let c_diff = c_origin.manhattan_distance(c_destination);
        if c_diff == 0 {
            return GeoPoint::invalid();
        }
        let slope_fact = (h_glide << RASTER_SLOPE_FACT) / c_diff;
        let c_int = self
            .cache
            .ground_intersection(c_origin, c_destination, h_origin, slope_fact, height_floor);
        if c_int.x < 0 {
            return GeoPoint::invalid();
        }
        self.projection.unproject_coarse(c_int)
    }
}

/// Exakt wie C++ std::max(a, b): bei Gleichheit, +-0 und NaN in a der erste Wert.
#[inline]
fn std_max(a: f64, b: f64) -> f64 {
    if a < b { b } else { a }
}
