// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Task/ProtectedRoutePlanner.{hpp,cpp} als einfache besitzende Hülle ohne Mutex/Thread.
//! Abweichungen der Form: die Hülle besitzt den `RoutePlannerGlue` (Original: Referenz) und bekommt die
//! Luftraum-Warnungsverwaltung je Aufruf (statt als Zeiger), damit sie ohne Rc/RefCell veränderbar bleibt.
//! Die Reach-Felder liegen in `Rc<RefCell<ReachState>>`, damit `ReachIntersectionTest` (ProtectedTaskManager)
//! dieselben Felder liest wie im Original (dort über den Zeiger auf ProtectedRoutePlanner).

use std::cell::RefCell;
use std::rc::Rc;

use engine_airspace::airspaces::Airspaces;
use engine_airspace::warning_manager::AirspaceWarningManager;
use engine_glide::glide_solvers::glide_polar::GlidePolar;
use engine_glide::glide_solvers::glide_settings::GlideSettings;
use engine_route::config::RoutePlannerConfig;
use engine_route::flat_triangle_fan::FlatTriangleFanVisitor;
use engine_route::reach_fan::ReachFan;
use engine_route::reach_result::ReachResult;
use engine_route::route_polars::RoutePolars;
use engine_route::terrain::RouteTerrain;
use geo_core::flat::FlatProjection;
use geo_core::{AGeoPoint, GeoBounds, SpeedVector};

use crate::route_planner_glue::RoutePlannerGlue;

pub struct ReachState {
    pub rpolars_reach: RoutePolars,
    pub reach_terrain: ReachFan,
    pub reach_working: ReachFan,
}

impl ReachState {
    pub fn new() -> Self {
        Self { rpolars_reach: RoutePolars::new(), reach_terrain: ReachFan::new(), reach_working: ReachFan::new() }
    }

    pub fn find_positive_arrival(&self, dest: &AGeoPoint) -> Option<ReachResult> {
        self.reach_terrain.find_positive_arrival(dest, &self.rpolars_reach)
    }
}

impl Default for ReachState {
    fn default() -> Self {
        Self::new()
    }
}

pub struct ProtectedRoutePlanner<'a> {
    airspaces: &'a Airspaces,
    route_planner: RoutePlannerGlue,
    reach: Rc<RefCell<ReachState>>,
}

impl<'a> ProtectedRoutePlanner<'a> {
    pub fn new(airspaces: &'a Airspaces) -> Self {
        Self { airspaces, route_planner: RoutePlannerGlue::new(), reach: Rc::new(RefCell::new(ReachState::new())) }
    }

    pub fn reach_state(&self) -> Rc<RefCell<ReachState>> {
        self.reach.clone()
    }

    pub fn route_planner(&self) -> &RoutePlannerGlue {
        &self.route_planner
    }

    pub fn route_planner_mut(&mut self) -> &mut RoutePlannerGlue {
        &mut self.route_planner
    }

    pub fn reset(&mut self) {
        self.clear_reach();
        self.route_planner.reset();
    }

    pub fn clear_reach(&mut self) {
        let mut r = self.reach.borrow_mut();
        r.reach_terrain.reset();
        r.reach_working.reset();
    }

    pub fn is_terrain_reach_empty(&self) -> bool {
        self.reach.borrow().reach_terrain.is_empty()
    }

    pub fn set_terrain(&mut self, terrain: Option<Rc<dyn RouteTerrain>>) {
        self.route_planner.set_terrain(terrain);
    }

    pub fn set_polars(
        &mut self,
        settings: &GlideSettings,
        config: &RoutePlannerConfig,
        glide_polar: &GlidePolar,
        safety_polar: &GlidePolar,
        wind: &SpeedVector,
        height_min_working: i32,
    ) {
        self.route_planner.update_polar(settings, config, glide_polar, safety_polar, wind, height_min_working);
    }

    pub fn solve_route(
        &mut self,
        warnings: Option<&AirspaceWarningManager<'_>>,
        dest: &AGeoPoint,
        start: &AGeoPoint,
        config: &RoutePlannerConfig,
        h_ceiling: i32,
    ) {
        self.route_planner.synchronise(self.airspaces, warnings, dest, start);
        self.route_planner.solve(dest, start, config, h_ceiling);
    }

    pub fn solve_reach(&mut self, origin: &AGeoPoint, config: &RoutePlannerConfig, h_ceiling: i32, do_solve: bool) {
        let rt = self.route_planner.solve_reach(origin, config, h_ceiling, do_solve, false);
        let rw = self.route_planner.solve_reach(origin, config, h_ceiling, do_solve, true);
        let rpolars = self.route_planner.get_reach_polar().clone();
        let mut r = self.reach.borrow_mut();
        r.reach_terrain = rt;
        r.reach_working = rw;
        r.rpolars_reach = rpolars;
    }

    pub fn get_terrain_reach_projection(&self) -> FlatProjection {
        *self.reach.borrow().reach_terrain.get_projection()
    }

    pub fn find_positive_arrival(&self, dest: &AGeoPoint) -> Option<ReachResult> {
        self.reach.borrow().find_positive_arrival(dest)
    }

    pub fn accept_in_range(&self, bounds: &GeoBounds, visitor: &mut dyn FlatTriangleFanVisitor, working: bool) {
        let r = self.reach.borrow();
        let reach = if working { &r.reach_working } else { &r.reach_terrain };
        reach.accept_in_range(bounds, visitor);
    }

    pub fn get_terrain_base(&self) -> i32 {
        self.reach.borrow().reach_terrain.get_terrain_base()
    }
}
