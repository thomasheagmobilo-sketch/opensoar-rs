// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Computer/RouteComputer.{hpp,cpp}. Die Hülle `ProtectedRoutePlanner` (samt `RoutePlannerGlue`) gehört
//! dem RouteComputer; die Luftraum-Warnungsverwaltung kommt je Aufruf (siehe protected_route_planner.rs).

use std::rc::Rc;

use basis_core::GpsClock;
use basis_core::rough::rough_altitude::RoughAltitude;
use engine_airspace::airspaces::Airspaces;
use engine_airspace::warning_manager::AirspaceWarningManager;
use engine_glide::glide_solvers::glide_polar::GlidePolar;
use engine_glide::glide_solvers::glide_settings::GlideSettings;
use engine_route::config::RoutePlannerConfig;
use engine_route::terrain::RouteTerrain;
use engine_task::task_type::TaskType;
use geo_core::AGeoPoint;

use crate::aircraft::to_aircraft_state;
use crate::protected_route_planner::ProtectedRoutePlanner;
use crate::state::{DerivedInfo, MoreData};

/// `RouteComputer::PERIOD` (5 s)
const PERIOD: f64 = 5.0;

pub struct RouteComputer<'a> {
    protected_route_planner: ProtectedRoutePlanner<'a>,
    route_clock: GpsClock,
    reach_clock: GpsClock,
    terrain: Option<Rc<dyn RouteTerrain>>,
    last_task_type: TaskType,
    last_active_tp: u32,
}

impl<'a> RouteComputer<'a> {
    pub fn new(airspace_database: &'a Airspaces) -> Self {
        Self {
            protected_route_planner: ProtectedRoutePlanner::new(airspace_database),
            route_clock: GpsClock::new(),
            reach_clock: GpsClock::new(),
            terrain: None,
            // im Original nicht initialisiert (ResetFlight setzt beide vor der Nutzung)
            last_task_type: TaskType::NONE,
            last_active_tp: 0,
        }
    }

    pub fn get_protected_route_planner(&self) -> &ProtectedRoutePlanner<'a> {
        &self.protected_route_planner
    }

    pub fn get_protected_route_planner_mut(&mut self) -> &mut ProtectedRoutePlanner<'a> {
        &mut self.protected_route_planner
    }

    pub fn clear_airspaces(&mut self) {
        self.protected_route_planner.route_planner_mut().reset();
    }

    pub fn reset_flight(&mut self) {
        self.route_clock.reset();
        self.reach_clock.reset();
        self.protected_route_planner.reset();
        self.last_task_type = TaskType::NONE;
        self.last_active_tp = 0;
    }

    #[allow(clippy::too_many_arguments)]
    pub fn process_route(
        &mut self,
        warnings: Option<&AirspaceWarningManager<'_>>,
        basic: &MoreData,
        calculated: &mut DerivedInfo,
        settings: &GlideSettings,
        config: &RoutePlannerConfig,
        glide_polar: &GlidePolar,
        safety_polar: &GlidePolar,
    ) {
        if !basic.location_available.is_valid() || !basic.nav_altitude_available() {
            return;
        }

        self.protected_route_planner.set_polars(
            settings,
            config,
            glide_polar,
            safety_polar,
            &calculated.get_wind_or_zero(),
            calculated.common_stats.height_min_working as i32,
        );

        self.reach(basic, calculated, config);
        self.terrain_warning(warnings, basic, calculated, config);
    }

    fn terrain_warning(
        &mut self,
        warnings: Option<&AirspaceWarningManager<'_>>,
        basic: &MoreData,
        calculated: &mut DerivedInfo,
        config: &RoutePlannerConfig,
    ) {
        let aircraft = to_aircraft_state(basic, calculated);
        let sol = calculated.task_stats.current_leg.solution_remaining.clone();

        if !sol.is_defined() {
            calculated.terrain.terrain_warning_location.set_invalid();
            return;
        }

        let start = AGeoPoint::new(aircraft.location, aircraft.altitude);
        let h_ceiling = RoughAltitude::from_int(std::cmp::max(
            basic.nav_altitude as i32 + 500,
            calculated.common_stats.height_max_working as i32,
        ))
        .as_int();
        // allow at least 500m of climb above current altitude as ceiling, in case
        // there are no actual working band stats.

        let mut v = sol.vector;
        if v.distance > 200000.0 {
            /* limit to reasonable distances (200km max.) to avoid overflow in GeoVector::EndPoint() */
            v.distance = 200000.0;
        }

        if self.terrain.is_some() {
            // sol.is_defined() ist hier immer wahr (oben geprüft); der else-Zweig des Originals
            // (SolveRoute(start, start)) ist unerreichbar und wird nicht nachgebildet.
            let dest = AGeoPoint::new(v.end_point(&start.point), sol.min_arrival_altitude);

            let mut dirty = self.route_clock.check_advance(basic.time, PERIOD);
            if !dirty {
                dirty = calculated.task_stats.active_index != self.last_active_tp
                    || calculated.common_stats.task_type != self.last_task_type;
                if dirty {
                    // restart clock
                    self.route_clock.reset();
                }
            }

            self.last_task_type = calculated.common_stats.task_type;
            self.last_active_tp = calculated.task_stats.active_index;

            if dirty {
                self.protected_route_planner.solve_route(warnings, &dest, &start, config, h_ceiling);
                calculated.planned_route.assign(self.protected_route_planner.route_planner().get_solution());
                calculated.terrain.terrain_warning_location =
                    self.protected_route_planner.route_planner().intersection(&start, &dest);
            }
            return;
        }

        calculated.terrain.terrain_warning_location.set_invalid();
    }

    fn reach(&mut self, basic: &MoreData, calculated: &mut DerivedInfo, config: &RoutePlannerConfig) {
        if !calculated.terrain.terrain_valid {
            /* without valid terrain information, we cannot calculate reachabilty,
               so let's skip that step completely */
            calculated.terrain.terrain_base_valid = false;
            self.protected_route_planner.clear_reach();
            return;
        }

        let do_solve = config.is_reach_enabled() && self.terrain.is_some();

        let state = to_aircraft_state(basic, calculated);
        let start = AGeoPoint::new(state.location, state.altitude);
        let h_ceiling = std::cmp::max(basic.nav_altitude as i32 + 500, calculated.common_stats.height_max_working as i32);

        if self.reach_clock.check_advance(basic.time, PERIOD) {
            self.protected_route_planner.solve_reach(&start, config, h_ceiling, do_solve);
            if do_solve {
                calculated.terrain.terrain_base = self.protected_route_planner.get_terrain_base() as f64;
                calculated.terrain.terrain_base_valid = true;
            }
        }
    }

    pub fn set_terrain(&mut self, terrain: Option<Rc<dyn RouteTerrain>>) {
        self.terrain = terrain.clone();
        self.protected_route_planner.set_terrain(terrain);
    }
}
