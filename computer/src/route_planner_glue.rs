// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Task/RoutePlannerGlue.{hpp,cpp}. `RasterTerrain::Lease` (Sperre) entfällt; das Gelände wird als
//! `Rc<dyn RouteTerrain>` gehalten (Attrappe oder `RasterMapTerrain` auf `terrain_core::RasterMap`).
//! Original ruft Solve/Intersection nur mit gesetztem Gelände auf (`Lease(*terrain)` mit nullptr wäre
//! undefiniert); hier laufen sie ohne Gelände einfach ohne.

use std::rc::Rc;

use engine_airspace::AbstractAirspace;
use engine_airspace::airspaces::Airspaces;
use engine_airspace::airspaces_terrain::TerrainHeight as AirTerrainHeight;
use engine_airspace::warning_manager::AirspaceWarningManager;
use engine_glide::glide_solvers::glide_polar::GlidePolar;
use engine_glide::glide_solvers::glide_settings::GlideSettings;
use engine_route::airspace_route::AirspaceRoute;
use engine_route::config::RoutePlannerConfig;
use engine_route::reach_fan::ReachFan;
use engine_route::route_planner::{Route, RoutePlanner};
use engine_route::route_polars::RoutePolars;
use engine_route::terrain::{RouteIntersection, RouteTerrain};
use geo_core::{AGeoPoint, GeoPoint, SpeedVector};
use terrain_core::map::RasterMap;

/// Adapter: echte `terrain_core::RasterMap` als `RouteTerrain` (Gegenstück zu `planner.SetTerrain(&terrain->map)`).
pub struct RasterMapTerrain {
    pub map: RasterMap,
}

impl RasterMapTerrain {
    pub fn new(map: RasterMap) -> Self {
        Self { map }
    }
}

impl RouteTerrain for RasterMapTerrain {
    fn is_defined(&self) -> bool {
        self.map.is_defined()
    }

    fn get_height(&self, location: &GeoPoint) -> AirTerrainHeight {
        AirTerrainHeight::new(self.map.get_height(location).get_value())
    }

    fn first_intersection(
        &self,
        origin: &GeoPoint,
        h_origin: i32,
        destination: &GeoPoint,
        h_destination: i32,
        h_virt: i32,
        h_ceiling: i32,
        h_safety: i32,
    ) -> RouteIntersection {
        let r = self.map.first_intersection(origin, h_origin, destination, h_destination, h_virt, h_ceiling, h_safety);
        RouteIntersection { location: r.location, height: r.height }
    }

    fn ground_intersection(
        &self,
        origin: &GeoPoint,
        h_origin: i32,
        h_glide: i32,
        destination: &GeoPoint,
        height_floor: i32,
    ) -> GeoPoint {
        self.map.ground_intersection(origin, h_origin, h_glide, destination, height_floor)
    }
}

/// `ActiveAirspacePredicate::operator()`: mit Warnungs-Verwaltung deren `IsActive`, sonst `AbstractAirspace::IsActive`.
/// Die Verwaltung sucht die Warnung des Luftraums über dessen Adresse (die Prädikate bekommen nur `&AbstractAirspace`).
pub fn active_airspace_predicate(warnings: Option<&AirspaceWarningManager<'_>>, airspace: &AbstractAirspace) -> bool {
    match warnings {
        Some(w) => {
            airspace.is_active()
                && (w.get_config().is_class_enabled(airspace.get_class_or_type())
                    || w.get_config().is_class_enabled(airspace.get_type_or_class()))
                && !w
                    .iter()
                    .any(|x| std::ptr::eq(x.get_airspace_ptr().as_ptr() as *const AbstractAirspace, airspace) && x.get_ack_day())
        }
        None => airspace.is_active(),
    }
}

pub struct RoutePlannerGlue {
    terrain: Option<Rc<dyn RouteTerrain>>,
    planner: RoutePlanner<AirspaceRoute>,
}

impl RoutePlannerGlue {
    pub fn new() -> Self {
        Self { terrain: None, planner: RoutePlanner::<AirspaceRoute>::new_airspace() }
    }

    pub fn terrain_set(&self) -> bool {
        self.terrain.is_some()
    }

    pub fn set_terrain(&mut self, terrain: Option<Rc<dyn RouteTerrain>>) {
        self.terrain = terrain.clone();
        self.planner.reset();
        self.planner.set_terrain(terrain);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn update_polar(
        &mut self,
        settings: &GlideSettings,
        config: &RoutePlannerConfig,
        polar: &GlidePolar,
        safety_polar: &GlidePolar,
        wind: &SpeedVector,
        height_min_working: i32,
    ) {
        self.planner.update_polar_terrain(settings, config, polar, safety_polar, wind, height_min_working);
    }

    pub fn synchronise(
        &mut self,
        master: &Airspaces,
        warnings: Option<&AirspaceWarningManager<'_>>,
        origin: &AGeoPoint,
        destination: &AGeoPoint,
    ) {
        /* ignore acked airspaces (if we have an AirspaceWarningManager) */
        self.planner.synchronise(master, &|a: &AbstractAirspace| active_airspace_predicate(warnings, a), origin, destination);
    }

    pub fn reset(&mut self) {
        self.planner.reset();
    }

    pub fn solve(&mut self, origin: &AGeoPoint, destination: &AGeoPoint, config: &RoutePlannerConfig, h_ceiling: i32) -> bool {
        self.planner.solve(origin, destination, config, h_ceiling)
    }

    pub fn get_solution(&self) -> &Route {
        self.planner.get_solution()
    }

    pub fn solve_reach(&mut self, origin: &AGeoPoint, config: &RoutePlannerConfig, h_ceiling: i32, do_solve: bool, working: bool) -> ReachFan {
        self.planner.solve_reach(origin, config, h_ceiling, do_solve, working)
    }

    pub fn get_reach_polar(&self) -> &RoutePolars {
        self.planner.d.t.get_reach_polar()
    }

    pub fn intersection(&self, origin: &AGeoPoint, destination: &AGeoPoint) -> GeoPoint {
        self.planner.intersection(origin, destination)
    }

    pub fn airspace_size(&self) -> u32 {
        self.planner.airspace_size()
    }
}

impl Default for RoutePlannerGlue {
    fn default() -> Self {
        Self::new()
    }
}

impl crate::thermal_base::TerrainHeights for RasterMapTerrain {
    fn height_or_0(&self, loc: &GeoPoint) -> f64 {
        self.map.get_height(loc).get_value_or_0() as f64
    }
}

impl crate::glide_computer_air_data::AirTerrain for RasterMapTerrain {
    fn get_terrain_height(&self, loc: &GeoPoint) -> terrain_core::types::TerrainHeight {
        self.map.get_height(loc)
    }
}
