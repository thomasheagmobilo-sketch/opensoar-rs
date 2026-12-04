// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Engine/Airspace/AirspacesTerrain.cpp, Terrain/Height.hpp

use geo_core::GeoPoint;

use crate::airspaces::Airspaces;

/// Terrain/Height.hpp: TerrainHeight
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TerrainHeight {
    value: i16,
}

impl TerrainHeight {
    pub const INVALID: i16 = -32768;
    pub const WATER_THRESHOLD: i16 = -30000;

    pub const fn new(value: i16) -> Self {
        Self { value }
    }

    pub const fn is_special(&self) -> bool {
        self.value <= Self::WATER_THRESHOLD
    }

    pub const fn is_invalid(&self) -> bool {
        self.value == Self::INVALID
    }

    pub const fn is_water(&self) -> bool {
        self.value > Self::INVALID && self.value <= Self::WATER_THRESHOLD
    }

    pub const fn get_value(&self) -> i16 {
        self.value
    }

    pub const fn get_value_or0(&self) -> i16 {
        if !self.is_special() { self.value } else { 0 }
    }
}

/// Ersatz für RasterTerrain (im Test synthetisches Gelände).
pub trait RasterTerrain {
    fn get_terrain_height(&self, location: &GeoPoint) -> TerrainHeight;
}

impl Airspaces {
    /// Airspaces::SetGroundLevels(const RasterTerrain&)
    pub fn set_ground_levels(&self, terrain: &dyn RasterTerrain) {
        for v in self.query_all() {
            // If we don't need the ground level we don't have to calculate it
            if !v.need_ground_level() {
                continue;
            }
            let c_flat = v.bbox.get_center();
            let g = self.get_projection().unproject_integer(c_flat);
            v.set_ground_level(terrain.get_terrain_height(&g).get_value_or0() as f64);
        }
    }
}
