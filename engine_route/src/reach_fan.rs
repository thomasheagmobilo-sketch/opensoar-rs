// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Engine/Route/ReachFan.hpp/.cpp
use crate::flat_triangle_fan::FlatTriangleFanVisitor;
use crate::flat_triangle_fan_tree::{FlatTriangleFanTree, ReachFanParms};
use crate::reach_result::{ReachResult, Validity};
use crate::route_polars::RoutePolars;
use crate::terrain::RouteTerrain;
use engine_airspace::airspaces_terrain::TerrainHeight;
use geo_core::flat::{AFlatGeoPoint, FlatProjection};
use geo_core::{AGeoPoint, GeoBounds};

const MIN_FLOOR_CLEARANCE: i32 = 100;

#[derive(Clone, Debug, Default)]
pub struct ReachFan {
    projection: FlatProjection,
    root: FlatTriangleFanTree,
    terrain_base: i32,
}

impl ReachFan {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_empty(&self) -> bool {
        self.root.is_empty()
    }

    pub fn get_projection(&self) -> &FlatProjection {
        &self.projection
    }

    pub fn reset(&mut self) {
        self.root.clear();
        self.terrain_base = 0;
    }

    pub fn solve(&mut self, origin: &AGeoPoint, rpolars: &RoutePolars, terrain: Option<&dyn RouteTerrain>, do_solve: bool) -> bool {
        self.reset();
        self.projection = FlatProjection::new(origin.point);

        let h = match terrain {
            Some(t) => t.get_height(&origin.point),
            None => TerrainHeight::new(TerrainHeight::INVALID),
        };
        let h2 = h.get_value_or0() as i32;

        let projection = self.projection;
        let mut parms = ReachFanParms::new(rpolars, &projection, self.terrain_base as i16, terrain);
        let ao = AFlatGeoPoint::from_point(projection.project_integer(&origin.point), origin.altitude as i32);

        if (!h.is_invalid() && origin.altitude <= h2.wrapping_add(rpolars.get_safety_height()) as f64)
            || origin.altitude
                < MIN_FLOOR_CLEARANCE.wrapping_add(rpolars.get_floor()).wrapping_add(rpolars.get_safety_height()) as f64
        {
            self.terrain_base = h2;
            self.root.dummy_reach(&ao);
            return false;
        }

        if do_solve {
            self.root.fill_reach_root(&ao, &mut parms);
        } else {
            self.root.dummy_reach(&ao);
        }

        if !h.is_invalid() {
            parms.terrain_base = h2;
            parms.terrain_counter = 1;
        } else {
            parms.terrain_base = 0;
            parms.terrain_counter = 0;
        }

        if parms.terrain.is_some() {
            self.root.update_terrain_base(ao.point, &mut parms);
        }

        self.terrain_base = parms.terrain_base;
        true
    }

    pub fn find_positive_arrival(&self, dest: &AGeoPoint, rpolars: &RoutePolars) -> Option<ReachResult> {
        if self.root.is_empty() {
            return None;
        }
        let d = self.projection.project_integer(&dest.point);
        let parms = ReachFanParms::new(rpolars, &self.projection, self.terrain_base as i16, None);

        let mut result_r = ReachResult::new();
        result_r.clear();

        result_r.direct = self.root.direct_arrival(d, &parms);

        if self.root.is_dummy() {
            return Some(result_r);
        }

        if (std::cmp::min(self.root.get_height(), result_r.direct) as f64) < dest.altitude {
            result_r.terrain = result_r.direct;
            result_r.terrain_valid = Validity::UNREACHABLE;
            return Some(result_r);
        }

        result_r.terrain = (dest.altitude - 1.0) as i32;
        let mut t = result_r.terrain;
        let ok = self.root.find_positive_arrival(d, &parms, &mut t);
        result_r.terrain = t;
        result_r.terrain_valid = if ok { Validity::VALID } else { Validity::UNREACHABLE };
        Some(result_r)
    }

    pub fn accept_in_range(&self, bounds: &GeoBounds, visitor: &mut dyn FlatTriangleFanVisitor) {
        if self.root.is_empty() {
            return;
        }
        let bb = self.projection.project(bounds);
        self.root.accept_in_range(&bb, visitor);
    }

    pub fn get_terrain_base(&self) -> i32 {
        self.terrain_base
    }
}

#[cfg(test)]
mod tests_w20 {
    use super::*;
    use engine_task::route_config::RoutePlannerConfig;
    use math_core::Angle;
    use geo_core::GeoPoint;

    /// Sicherheitshoehe saettigt auf i32::MAX: die int-Summe laeuft wie in C++ (arm64) modulo 2^32 um,
    /// statt mit overflow-checks zu paniken (Differenzlauf w20).
    #[test]
    fn riesige_sicherheitshoehe_laeuft_um() {
        let cfg = RoutePlannerConfig { safety_height_terrain: 3.0e9, ..Default::default() };
        let mut rp = RoutePolars::new();
        rp.set_config(&cfg, 3000, 3000);
        let mut fan = ReachFan::new();
        let o = AGeoPoint { point: GeoPoint::new(Angle::degrees(8.0), Angle::degrees(50.0)), altitude: 1000.0 };
        // Ergebnis: 100 + MAX laeuft auf negativ um, die Bedingung ist falsch, der Faecher wird berechnet
        assert!(fan.solve(&o, &rp, None, true));
    }
}
