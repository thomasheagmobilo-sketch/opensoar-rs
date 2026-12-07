// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Computer/GlideComputer.{hpp,cpp}, GlideComputerInterface.{hpp,cpp}: der Orchestrator mit der
//! Aufrufreihenfolge des Originals. Seiteneffekte (InputEvents, Message, Logger) landen als `Event`
//! in `events`. Die Task-Ereignisse (`GlideComputerTaskEvents`) werden als geordnete Liste
//! aufgesammelt und gleich nach dem Aufruf in den Task-Manager abgearbeitet (siehe `drain_task_events`).
//!
//! Abweichungen vom Original (Besitz statt Zeiger):
//! * `idle_clock` und `last_team_code_update` (im Original eine Datei-`static PeriodClock`) arbeiten mit
//!   der vom Aufrufer gelieferten Uhr `steady_now` (Nanosekunden), nicht mit der echten Uhr.
//! * `last_team_code_update` gehört der Instanz statt dem Prozess.

use std::cell::RefCell;
use std::rc::Rc;

use basis_core::time::broken_date::BrokenDate;
use basis_core::time::broken_date_time::BrokenDateTime;
use basis_core::time::delta_time::DeltaTime;
use basis_core::time::period_clock::PeriodClock;
use engine_airspace::airspaces::Airspaces;
use engine_contest::solvers::retrospective::Retrospective;
use engine_route::terrain::RouteTerrain;
use engine_task::points::TaskWaypoint;
use engine_task::task_events::TaskEvents;
use engine_trace_wp::waypoint::Waypoints;
use geo_core::GeoPoint;

use crate::condition_monitor::airspace_enter::MoreConditionMonitors;
use crate::condition_monitor::ConditionMonitors;
use crate::cu_computer::CuComputer;
use crate::events::{Event, Gce};
use crate::glide_computer_air_data::{AirTerrain, GlideComputerAirData};
use crate::glide_computer_blackboard::GlideComputerBlackboard;
use crate::log_computer::LogComputer;
use crate::protected_task_manager::ProtectedTaskManager;
use crate::route_planner_glue::RasterMapTerrain;
use crate::settings::ComputerSettings;
use crate::stats_computer::StatsComputer;
use crate::task_computer::TaskComputer;
use crate::warning_computer::WarningComputer;

const MS: i64 = 1_000_000;

/// Eintrag der Warteschlange von `GlideComputerTaskEvents`
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pending {
    Gce(Gce),
    /// `computer->OnStartTask()`
    StartTask,
    /// `computer->OnTransitionEnter()`
    TransitionEnter,
}

/// GlideComputerInterface.{hpp,cpp}
#[derive(Default)]
pub struct GlideComputerTaskEvents {
    pub pending: Vec<Pending>,
}

impl TaskEvents for GlideComputerTaskEvents {
    fn enter_transition(&mut self, _tp: &TaskWaypoint) {
        self.pending.push(Pending::TransitionEnter);
    }

    fn exit_transition(&mut self, _tp: &TaskWaypoint) {}

    fn request_arm(&mut self, _tp: &TaskWaypoint) {
        self.pending.push(Pending::Gce(Gce::ArmReady));
    }

    fn active_advanced(&mut self, _tp: &TaskWaypoint, _i: i32) {
        self.pending.push(Pending::Gce(Gce::TaskNextWaypoint));
    }

    fn task_start(&mut self) {
        self.pending.push(Pending::Gce(Gce::TaskStart));
        self.pending.push(Pending::StartTask);
    }

    fn task_finish(&mut self) {
        self.pending.push(Pending::Gce(Gce::TaskFinish));
    }
}

pub struct GlideComputer<'a> {
    pub bb: GlideComputerBlackboard,

    air_data_computer: GlideComputerAirData,
    warning_computer: WarningComputer<'a>,
    task_computer: TaskComputer<'a>,
    stats_computer: StatsComputer,
    log_computer: LogComputer,
    cu_computer: CuComputer,
    condition_monitors: ConditionMonitors,
    idle_condition_monitors: MoreConditionMonitors,

    waypoints: &'a Waypoints,
    retrospective: Retrospective,

    pub team_code_ref_id: i32,
    pub team_code_ref_found: bool,
    pub team_code_ref_location: GeoPoint,

    pub idle_clock: PeriodClock,
    pub trace_history_time: DeltaTime,
    pub last_team_code_update: PeriodClock,

    terrain: Option<Rc<RasterMapTerrain>>,
    task_events: Rc<RefCell<GlideComputerTaskEvents>>,

    /// Uhr für `idle_clock` und `last_team_code_update` (Nanosekunden, vom Aufrufer gesetzt)
    pub steady_now: i64,
    /// Aufgezeichnete Seiteneffekte (InputEvents, Message, Logger)
    pub events: Vec<Event>,
}

impl<'a> GlideComputer<'a> {
    pub fn new(
        settings: &ComputerSettings,
        way_points: &'a Waypoints,
        airspace_database: &'a Airspaces,
        mut task: ProtectedTaskManager,
        steady_now: i64,
    ) -> Self {
        let task_events = Rc::new(RefCell::new(GlideComputerTaskEvents::default()));
        let te: Rc<RefCell<dyn TaskEvents>> = task_events.clone();
        task.exclusive_lease().set_task_events(te);

        let warning_computer = WarningComputer::new(&settings.airspace.warnings, airspace_database);
        let task_computer = TaskComputer::new(task, airspace_database);
        let mut bb = GlideComputerBlackboard::new();
        bb.computer_settings = settings.clone();
        let mut idle_clock = PeriodClock::new();
        idle_clock.update(steady_now);
        Self {
            bb,
            air_data_computer: GlideComputerAirData::new(),
            warning_computer,
            task_computer,
            stats_computer: StatsComputer::new(),
            log_computer: LogComputer::new(),
            cu_computer: CuComputer::new(),
            condition_monitors: ConditionMonitors::new(),
            idle_condition_monitors: MoreConditionMonitors::new(),
            waypoints: way_points,
            retrospective: Retrospective::new(),
            team_code_ref_id: -1,
            // im Original nicht initialisiert (wird erst nach team_code_ref_id gelesen)
            team_code_ref_found: false,
            team_code_ref_location: GeoPoint::zero(),
            idle_clock,
            trace_history_time: DeltaTime::new(),
            last_team_code_update: PeriodClock::new(),
            terrain: None,
            task_events,
            steady_now,
            events: Vec::new(),
        }
    }

    pub fn task_computer(&self) -> &TaskComputer<'a> {
        &self.task_computer
    }

    pub fn task_computer_mut(&mut self) -> &mut TaskComputer<'a> {
        &mut self.task_computer
    }

    pub fn warning_computer(&self) -> &WarningComputer<'a> {
        &self.warning_computer
    }

    pub fn warning_computer_mut(&mut self) -> &mut WarningComputer<'a> {
        &mut self.warning_computer
    }

    pub fn air_data_computer(&self) -> &GlideComputerAirData {
        &self.air_data_computer
    }

    pub fn stats_computer(&self) -> &StatsComputer {
        &self.stats_computer
    }

    pub fn cu_computer(&self) -> &CuComputer {
        &self.cu_computer
    }

    pub fn log_computer_mut(&mut self) -> &mut LogComputer {
        &mut self.log_computer
    }

    pub fn retrospective(&self) -> &Retrospective {
        &self.retrospective
    }

    pub fn expire(&mut self) {
        let clock = self.bb.gps_info.clock;
        self.bb.calculated_info.expire(clock);
    }

    pub fn clear_airspaces(&mut self) {
        self.task_computer.clear_airspaces();
    }

    pub fn set_contest_incremental(&mut self, incremental: bool) {
        self.task_computer.set_contest_incremental(incremental);
    }

    pub fn set_terrain(&mut self, terrain: Option<Rc<RasterMapTerrain>>) {
        self.terrain = terrain.clone();
        let rt: Option<Rc<dyn RouteTerrain>> = terrain.map(|t| t as Rc<dyn RouteTerrain>);
        self.task_computer.set_terrain(rt);
    }

    pub fn reset_flight(&mut self, full: bool) {
        self.bb.reset_flight(full);
        self.air_data_computer.reset_flight(&mut self.bb.calculated_info, full);
        self.task_computer.reset_flight(full);
        self.stats_computer.reset_flight(full);
        self.log_computer.reset();
        self.retrospective.reset();

        self.cu_computer.reset();
        self.warning_computer.reset();

        self.trace_history_time.reset();
    }

    pub fn initialise(&mut self) {
        self.reset_flight(true);
    }

    /// Arbeitet die seit dem letzten Aufruf vom Task-Manager gemeldeten Ereignisse in Reihenfolge ab.
    fn drain_task_events(&mut self) {
        let pending = std::mem::take(&mut self.task_events.borrow_mut().pending);
        for p in pending {
            match p {
                Pending::Gce(g) => self.events.push(Event::Gce(g)),
                Pending::StartTask => self.on_start_task(),
                Pending::TransitionEnter => self.on_transition_enter(),
            }
        }
    }

    /// returns true if idle needs processing
    pub fn process_gps(&mut self, force: bool) -> bool {
        let basic = self.bb.gps_info.clone();
        let settings = self.bb.computer_settings.clone();

        let last_flying = self.bb.calculated_info.flight.flying;

        if basic.time_available.is_valid() {
            /* use UTC offset to calculate local time */
            let utc_offset = i64::from(settings.utc_offset.as_seconds());

            self.bb.calculated_info.date_time_local = if basic.date_time_utc.is_date_plausible() {
                /* known date: apply UTC offset to BrokenDateTime, which may
                increment/decrement date */
                basic.date_time_utc.add_seconds(utc_offset)
            } else {
                /* unknown date: apply UTC offset only to BrokenTime, leave the
                BrokenDate part invalid as it was */
                BrokenDateTime::from_date_time(BrokenDate::invalid(), basic.date_time_utc.time.add_seconds(utc_offset))
            };
        } else {
            self.bb.calculated_info.date_time_local = BrokenDateTime::invalid();
        }

        self.bb.calculated_info.expire(basic.clock);

        // Process basic information
        let terrain = self.terrain.clone();
        let air: Option<&dyn AirTerrain> = terrain.as_deref().map(|t| t as &dyn AirTerrain);
        self.air_data_computer.process_basic(air, &basic, &mut self.bb.calculated_info, &settings);

        // Process basic task information
        let last_finished = self.bb.calculated_info.ordered_task_stats.task_finished;

        self.task_computer.process_basic_task(&basic, &mut self.bb.calculated_info, &settings, force);
        self.drain_task_events();

        self.calculate_working_band();

        self.task_computer.process_more_task(
            Some(self.warning_computer.get_manager()),
            &basic,
            &mut self.bb.calculated_info,
            &settings,
        );

        if !last_finished && self.bb.calculated_info.ordered_task_stats.task_finished {
            self.on_finish_task();
        }

        // Check if everything is okay with the gps time and process it
        self.air_data_computer.flight_times(&basic, &mut self.bb.calculated_info, &settings);

        self.takeoff_landing(last_flying);

        self.task_computer.process_auto_task(&self.bb.calculated_info);
        self.drain_task_events();

        // Process extended information
        self.air_data_computer.process_vertical(air, self.waypoints, &basic, &mut self.bb.calculated_info, &settings);

        self.stats_computer.process_climb_events(&self.bb.calculated_info);

        self.cu_computer.compute(&basic, &self.bb.calculated_info, &settings);

        // Calculate the team code
        self.calculate_own_team_code();

        // Calculate the bearing and range of the teammate
        self.calculate_teammate_bearing_range();

        // update basic trace history
        if basic.time_available.is_valid() {
            let dt = self.trace_history_time.update(basic.time, 0.5, 30.0);
            if dt > 0.0 {
                self.bb.calculated_info.trace_history.append(&engine_glide::navigation::MoreData {
                    brutto_vario: basic.brutto_vario,
                    netto_vario: basic.netto_vario,
                    clock: basic.clock,
                });
            } else if dt < 0.0 {
                /* time warp */
                self.bb.calculated_info.trace_history.clear();
            }
        }

        self.calculate_vario_scale();

        // Update the ConditionMonitors
        self.condition_monitors.update(&basic, &self.bb.calculated_info, &settings, &mut self.events);

        // idle_clock.CheckUpdate(500 ms)
        let now = self.steady_now;
        let due = self.idle_clock.check(now, 500 * MS);
        if due {
            self.idle_clock.update(now);
        }
        due
    }

    pub fn process_idle(&mut self, exhaustive: bool) {
        let basic = self.bb.gps_info.clone();
        let settings = self.bb.computer_settings.clone();

        // Log GPS fixes for internal usage
        // (snail trail, stats, contest, ...)
        self.stats_computer.do_logging(&basic, &self.bb.calculated_info);
        self.log_computer.run(&basic, &self.bb.calculated_info, &settings.logger, &mut self.events);

        self.task_computer.process_idle(&basic, &mut self.bb.calculated_info, &settings, exhaustive);
        self.drain_task_events();

        let mut warnings_info = self.bb.calculated_info.airspace_warnings;
        self.warning_computer.update(&settings, &basic, &self.bb.calculated_info, &mut warnings_info);
        self.bb.calculated_info.airspace_warnings = warnings_info;

        self.idle_condition_monitors.update(
            &basic,
            &self.bb.calculated_info,
            &settings,
            self.warning_computer.get_manager(),
            &mut self.events,
        );

        // Calculate summary of flight
        if basic.location_available.is_valid() {
            self.retrospective.update_sample(self.waypoints, &basic.location);
        }
    }

    pub fn process_exhaustive(&mut self) {
        self.process_idle(true);
    }

    fn determine_team_code_ref_location(&mut self) -> bool {
        let settings = self.bb.computer_settings.team_code;

        if settings.team_code_reference_waypoint < 0 {
            return false;
        }

        if settings.team_code_reference_waypoint == self.team_code_ref_id {
            return self.team_code_ref_found;
        }

        self.team_code_ref_id = settings.team_code_reference_waypoint;
        match self.waypoints.lookup_id(self.team_code_ref_id as u32) {
            None => {
                self.team_code_ref_found = false;
                false
            }
            Some(wp) => {
                self.team_code_ref_location = wp.0.borrow().location;
                self.team_code_ref_found = true;
                true
            }
        }
    }

    fn calculate_own_team_code(&mut self) {
        // No reference waypoint for teamcode calculation chosen -> cancel
        if !self.determine_team_code_ref_location() {
            return;
        }

        // Only calculate every 10sec otherwise cancel calculation
        let now = self.steady_now;
        if !self.last_team_code_update.check(now, 10_000 * MS) {
            return;
        }
        self.last_team_code_update.update(now);

        // Get bearing and distance to the reference waypoint
        let v = self.team_code_ref_location.distance_bearing(&self.bb.gps_info.location);

        // Save teamcode to Calculated
        self.bb.calculated_info.team.own_teammate_code.update(v.bearing, v.distance);
    }

    fn calculate_teammate_bearing_range(&mut self) {
        let settings = self.bb.computer_settings.team_code;

        // No reference waypoint for teamcode calculation chosen -> cancel
        if !self.determine_team_code_ref_location() {
            return;
        }

        let location = self.bb.gps_info.location;
        let reference = self.team_code_ref_location;
        let team = &mut self.bb.calculated_info.team;

        if settings.team_flarm_id != 0 {
            // ComputeFlarmTeam
            let traffic = &self.bb.gps_info.flarm.traffic;
            let found = traffic.find_traffic(settings.team_flarm_id).map(|i| &traffic.array[i]);
            match found {
                Some(t) if t.location_available => {
                    // Set Teammate location to FLARM contact location
                    team.teammate_location = t.location;
                    team.teammate_vector = location.distance_bearing(&t.location);
                    team.teammate_available = true;

                    // Calculate distance and bearing from teammate to reference waypoint
                    let v = reference.distance_bearing(&t.location);

                    // Calculate TeamCode and save it in Calculated
                    team.flarm_teammate_code.update(v.bearing, v.distance);
                    team.flarm_teammate_code_current = true;
                }
                _ => {
                    team.flarm_teammate_code_current = false;
                }
            }
        } else if settings.team_code.is_defined() {
            team.flarm_teammate_code.clear();

            // ComputeTeamCode: Calculate bearing and distance to teammate
            team.teammate_location = settings.team_code.get_location(reference);
            team.teammate_vector = location.distance_bearing(&team.teammate_location);
            team.teammate_available = true;
        } else {
            team.teammate_available = false;
            team.flarm_teammate_code.clear();
        }
    }

    fn on_takeoff(&mut self) {
        // reset stats on takeoff
        self.air_data_computer.reset_flight(&mut self.bb.calculated_info, false);

        // save stats in case we never finish
        self.bb.save_finish();
    }

    fn on_landing(&mut self) {
        // JMWX  restore data calculated at finish so
        // user can review flight as at finish line
        if self.bb.calculated_info.ordered_task_stats.task_finished {
            self.bb.restore_finish();
        }
    }

    fn takeoff_landing(&mut self, last_flying: bool) {
        if self.bb.calculated_info.flight.flying && !last_flying {
            self.on_takeoff();
        } else if !self.bb.calculated_info.flight.flying && last_flying {
            self.on_landing();
        }
    }

    pub fn on_start_task(&mut self) {
        self.bb.start_task();
        self.air_data_computer.reset_stats();
        self.stats_computer.start_task(&self.bb.gps_info);
        self.log_computer.start_task(&self.bb.gps_info, &mut self.events);
    }

    pub fn on_finish_task(&mut self) {
        self.bb.save_finish();
    }

    pub fn on_transition_enter(&mut self) {
        self.log_computer.set_fast_logging();
    }

    fn calculate_working_band(&mut self) {
        let basic = &self.bb.gps_info;
        let calculated = &mut self.bb.calculated_info;
        let settings = &self.bb.computer_settings;
        let fs = self.stats_computer.get_flight_stats();

        calculated.common_stats.height_min_working = fs.get_min_working_height();
        if calculated.terrain.terrain_base_valid {
            calculated.common_stats.height_min_working = calculated
                .common_stats
                .height_min_working
                .max(calculated.terrain.get_terrain_base_fallback() + settings.task.safety_height_arrival);
        }
        calculated.common_stats.height_max_working =
            calculated.common_stats.height_min_working.max(fs.get_max_working_height());

        calculated.common_stats.height_fraction_working = 1.0; // fallback;

        if basic.nav_altitude_available() {
            calculated.common_stats.height_max_working = calculated.common_stats.height_max_working.max(basic.nav_altitude);
            calculated.common_stats.height_fraction_working =
                calculated.calculate_working_fraction(basic.nav_altitude, settings.task.safety_height_arrival);
        }
    }

    fn calculate_vario_scale(&mut self) {
        let calculated = &mut self.bb.calculated_info;
        let glide_polar = &self.bb.computer_settings.polar.glide_polar_task;
        let fs = self.stats_computer.get_flight_stats();
        calculated.common_stats.vario_scale_positive = fs.get_vario_scale_positive().max(glide_polar.get_mc());
        calculated.common_stats.vario_scale_negative = fs.get_vario_scale_negative().min(-glide_polar.get_s_best_ld());
    }
}
