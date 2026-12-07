// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Computer/TaskComputer.{hpp,cpp}. Der TaskComputer besitzt hier den ProtectedTaskManager
//! (im Original nur Referenz); die Luftraum-Warnungsverwaltung kommt je Aufruf.

use std::rc::Rc;

use basis_core::{RoughAltitude, RoughVSpeed};
use engine_airspace::airspaces::Airspaces;
use engine_airspace::warning_manager::AirspaceWarningManager;
use engine_contest::settings::ContestSettings;
use engine_glide::AircraftState;
use engine_route::terrain::RouteTerrain;
use engine_task::stats::ElementStat;
use engine_trace_wp::trace::point::TracePoint;
use nmea::validity::Validity;

use crate::aircraft::to_aircraft_state;
use crate::contest_computer::ContestComputer;
use crate::protected_task_manager::ProtectedTaskManager;
use crate::route_computer::RouteComputer;
use crate::settings::ComputerSettings;
use crate::state::{DerivedInfo, MoreData};
use crate::trace_computer::TraceComputer;

pub struct TaskComputer<'a> {
    pub task: ProtectedTaskManager,
    pub route: RouteComputer<'a>,
    pub trace: TraceComputer,
    pub contest: ContestComputer,

    last_state: AircraftState,
    valid_last_state: bool,
    last_flying: bool,
    last_location_available: Validity,
}

/// `Predicted()` in TaskComputer.cpp
fn predicted(settings: &ContestSettings, basic: &MoreData, current_leg: &ElementStat) -> TracePoint {
    if !basic.time_available.is_valid()
        || !basic.gps_altitude_available.is_valid()
        || !settings.predict
        || !current_leg.location_remaining.is_valid()
        || !current_leg.solution_remaining.is_defined()
    {
        return TracePoint::invalid();
    }

    /* predict that the next task point will be reached, using the
    calculated remaining time and the minimum arrival altitude */
    TracePoint::new(
        current_leg.location_remaining,
        (basic.time + current_leg.time_remaining_now).to_duration() as u32,
        RoughAltitude::from_double(current_leg.solution_remaining.min_arrival_altitude),
        RoughVSpeed::new(0.0),
        0,
    )
}

impl<'a> TaskComputer<'a> {
    pub fn new(mut task: ProtectedTaskManager, airspace_database: &'a Airspaces) -> Self {
        let route = RouteComputer::new(airspace_database);
        task.set_route_planner(Some(route.get_protected_route_planner()));
        Self {
            task,
            route,
            trace: TraceComputer::new(),
            contest: ContestComputer::new(),
            // im Original nicht initialisiert; wird vor Nutzung per valid_last_state geschützt
            last_state: AircraftState::blank(),
            valid_last_state: false,
            last_flying: false,
            last_location_available: Validity::default(),
        }
    }

    pub fn clear_airspaces(&mut self) {
        self.route.clear_airspaces();
    }

    pub fn reset_flight(&mut self, _full: bool) {
        self.task.reset();
        self.route.reset_flight();
        self.trace.reset();
        self.contest.reset();

        self.valid_last_state = false;
        self.last_flying = false;

        self.last_location_available.clear();
    }

    pub fn process_basic_task(
        &mut self,
        basic: &MoreData,
        calculated: &mut DerivedInfo,
        settings_computer: &ComputerSettings,
        force: bool,
    ) {
        self.trace.update(&settings_computer.contest, basic, calculated);

        let task = self.task.exclusive_lease();

        task.set_task_behaviour(&settings_computer.task);

        if force
            || (self.last_location_available.is_valid()
                && basic.location_available.modified(&self.last_location_available))
        {
            let current_as = to_aircraft_state(basic, calculated);
            let last_as = if self.valid_last_state { self.last_state } else { current_as };

            task.update(&current_as, &last_as);

            self.last_state = current_as;
            self.valid_last_state = true;

            let fallback_mc = if calculated.climb.last_thermal.is_defined() && calculated.climb.last_thermal_average_smooth > 0.0 {
                calculated.climb.last_thermal_average_smooth
            } else {
                0.0
            };
            if task.update_auto_mc(&current_as, fallback_mc) {
                calculated.provide_auto_mac_cready(basic.clock, task.get_glide_polar().get_mc());
            }
        }

        self.last_location_available = basic.location_available;

        calculated.task_stats = task.get_stats().clone();
        calculated.ordered_task_stats = task.get_ordered_task().get_stats().clone();
        calculated.common_stats = task.get_common_stats().clone();
        calculated.glide_polar_safety = task.get_safety_polar().clone();
    }

    pub fn process_more_task(
        &mut self,
        warnings: Option<&AirspaceWarningManager<'_>>,
        basic: &MoreData,
        calculated: &mut DerivedInfo,
        settings_computer: &ComputerSettings,
    ) {
        let glide_polar = &settings_computer.polar.glide_polar_task;
        let safety_polar = calculated.glide_polar_safety.clone();

        self.route.process_route(
            warnings,
            basic,
            calculated,
            &settings_computer.task.glide,
            &settings_computer.task.route_planner,
            glide_polar,
            &safety_polar,
        );

        if settings_computer.features.block_stf_enabled {
            calculated.v_stf = calculated.common_stats.v_block;
        } else {
            calculated.v_stf = calculated.common_stats.v_dolphin;
        }

        if calculated.task_stats.current_leg.vector_remaining.is_valid() {
            let v = calculated.task_stats.current_leg.vector_remaining;
            calculated.auto_zoom_distance = v.distance;
        }
    }

    pub fn set_terrain(&mut self, terrain: Option<Rc<dyn RouteTerrain>>) {
        self.route.set_terrain(terrain);
    }

    pub fn set_contest_incremental(&mut self, incremental: bool) {
        self.contest.set_incremental(incremental);
    }

    /// Auto-create a task on takeoff that leads back home.
    pub fn process_auto_task(&mut self, calculated: &DerivedInfo) {
        if !calculated.flight.flying {
            /* not flying (yet) */
            self.last_flying = false;
            return;
        }

        if self.last_flying {
            /* still flying, not a takeoff */
            return;
        }

        self.last_flying = true;

        if calculated.terrain.altitude_agl_valid && calculated.terrain.altitude_agl > 500.0 {
            return;
        }

        self.task.exclusive_lease().takeoff_autotask(&calculated.flight.takeoff_location, calculated.terrain.terrain_altitude);
    }

    pub fn process_idle(
        &mut self,
        basic: &MoreData,
        calculated: &mut DerivedInfo,
        settings_computer: &ComputerSettings,
        exhaustive: bool,
    ) {
        self.contest.set_predicted(
            &self.trace,
            &predicted(&settings_computer.contest, basic, &calculated.task_stats.current_leg),
        );

        if exhaustive {
            self.contest.solve_exhaustive(&self.trace, &settings_computer.contest, &mut calculated.contest_stats);
        } else {
            self.contest.solve(&self.trace, &settings_computer.contest, &mut calculated.contest_stats);
        }

        let as_ = to_aircraft_state(basic, calculated);

        self.task.exclusive_lease().update_idle(&as_);
    }
}
