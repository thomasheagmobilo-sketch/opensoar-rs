// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Waypoint/Factory.{hpp,cpp}

use engine_trace_wp::waypoint::{Waypoint, WaypointOrigin};
use geo_core::GeoPoint;
use terrain_core::types::TerrainHeight;

/// Entspricht `RasterTerrain::GetTerrainHeight`
pub trait TerrainLookup {
    fn get_terrain_height(&self, location: &GeoPoint) -> TerrainHeight;
}

#[derive(Clone, Copy)]
pub struct WaypointFactory<'a> {
    origin: WaypointOrigin,
    terrain: Option<&'a dyn TerrainLookup>,
}

impl<'a> WaypointFactory<'a> {
    pub fn new(origin: WaypointOrigin, terrain: Option<&'a dyn TerrainLookup>) -> Self {
        Self { origin, terrain }
    }

    pub fn create(&self, location: GeoPoint) -> Waypoint {
        let mut w = Waypoint::new(location);
        w.origin = self.origin;
        w.original_id = 0;
        w
    }

    pub fn fallback_elevation(&self, waypoint: &mut Waypoint) -> bool {
        if let Some(t) = self.terrain {
            let h = t.get_terrain_height(&waypoint.location);
            if !h.is_special() {
                waypoint.elevation = h.get_value() as f64;
                waypoint.has_elevation = true;
                return true;
            }
        }
        false
    }
}
