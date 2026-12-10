// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! `TaskManager` (Engine/Task/TaskManager.cpp/.hpp). Die Aufgabenarten liegen als
//! Felder vor, `active_task` ist ein Aufzaehlungswert statt eines Zeigers.

use crate::abstract_task::AbstractTask;
use crate::ordered::validation_error::is_error;
use crate::ordered::{OrderedTask, OrderedTaskSettings, RangeAndRadial, TaskFactoryType};
use crate::route_config::RoutePolar;
use crate::stats::{CommonStats, TaskStats};
use crate::task_behaviour::{AbortTaskMode, TaskBehaviour};
use crate::task_events::TaskEvents;
use crate::task_type::TaskType;
use crate::unordered::abort_intersection_test::AbortIntersectionTest;
use crate::unordered::{AlternateTask, GotoTask};
use crate::waypoint::WaypointPtr;
use crate::waypoint_source::WaypointSource;
use basis_core::TimeStamp;
use engine_glide::{AircraftState, GlidePolar};
use geo_core::{AltitudeReference, GeoPoint, GeoVector};
use std::cell::RefCell;
use std::rc::Rc;

/// Wert von `active_task` (Zeiger im Original).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActiveTask {
    None,
    Ordered,
    Abort,
    Goto,
}

pub struct TaskManager {
    glide_polar: GlidePolar,
    safety_polar: GlidePolar,
    task_behaviour: TaskBehaviour,
    ordered_task: OrderedTask,
    goto_task: GotoTask,
    abort_task: AlternateTask,
    mode: TaskType,
    active_task: ActiveTask,
    null_stats: TaskStats,
    common_stats: CommonStats,
}

impl TaskManager {
    pub fn new(tb: &TaskBehaviour, wps: Rc<dyn WaypointSource>) -> Self {
        let mut null_stats = TaskStats::default();
        null_stats.reset();
        Self {
            glide_polar: GlidePolar::invalid(),
            safety_polar: GlidePolar::invalid(),
            task_behaviour: tb.clone(),
            ordered_task: OrderedTask::new(tb),
            goto_task: GotoTask::new(tb, wps.clone()),
            abort_task: AlternateTask::new(tb, wps),
            mode: TaskType::NONE,
            active_task: ActiveTask::None,
            null_stats,
            common_stats: CommonStats::default(),
        }
    }

    /// `SetTaskEvents`: alle drei Aufgaben bekommen dieselbe Schnittstelle.
    pub fn set_task_events(&mut self, events: Rc<RefCell<dyn TaskEvents>>) {
        self.ordered_task.base_mut().set_task_events(events.clone());
        self.goto_task.base_mut().set_task_events(events.clone());
        self.abort_task.base_mut().set_task_events(events);
    }

    pub fn set_task_behaviour(&mut self, behaviour: &TaskBehaviour) {
        self.task_behaviour = behaviour.clone();
        self.safety_polar.set_mc(self.task_behaviour.safety_mc);
        self.ordered_task.set_task_behaviour(behaviour);
        self.goto_task.set_task_behaviour(behaviour);
        self.abort_task.set_task_behaviour(behaviour);
    }

    pub fn set_ordered_task_settings(&mut self, otb: &OrderedTaskSettings) {
        self.ordered_task.set_ordered_task_settings(otb);
    }

    pub fn get_ordered_task(&self) -> &OrderedTask {
        &self.ordered_task
    }

    pub fn get_ordered_task_mut(&mut self) -> &mut OrderedTask {
        &mut self.ordered_task
    }

    /// `TaskManager::SetTaskAdvance` (k9: Ueberwachung/TaskAdvanceMonitor)
    pub fn set_task_advance(&mut self) -> &mut crate::ordered::task_advance::SmartTaskAdvance {
        self.ordered_task.set_task_advance()
    }

    pub fn get_goto_task(&self) -> &GotoTask {
        &self.goto_task
    }

    pub fn get_abort_task(&self) -> &AlternateTask {
        &self.abort_task
    }

    pub fn get_task_behaviour(&self) -> &TaskBehaviour {
        &self.task_behaviour
    }

    pub fn get_mode(&self) -> TaskType {
        self.mode
    }

    pub fn is_mode(&self, mode: TaskType) -> bool {
        self.mode == mode
    }

    pub fn get_active_task(&self) -> ActiveTask {
        self.active_task
    }

    pub fn get_glide_polar(&self) -> &GlidePolar {
        &self.glide_polar
    }

    pub fn get_safety_polar(&self) -> &GlidePolar {
        &self.safety_polar
    }

    /// `GetReachPolar`.
    pub fn get_reach_polar(&self) -> &GlidePolar {
        match self.task_behaviour.route_planner.reach_polar_mode {
            RoutePolar::TASK => &self.glide_polar,
            RoutePolar::SAFETY => &self.safety_polar,
        }
    }

    pub fn get_common_stats(&self) -> &CommonStats {
        &self.common_stats
    }

    pub fn stats_valid(&self) -> bool {
        self.get_stats().task_valid
    }

    pub fn get_alternates(&self) -> &crate::unordered::alternate_task::AlternateList {
        self.abort_task.get_alternates()
    }

    pub fn abort(&mut self) {
        self.set_mode(TaskType::ABORT);
    }

    pub fn resume(&mut self) {
        self.set_mode(TaskType::ORDERED);
    }

    /// `SetMode` (privat im Original, vom Treiber ueber abort/resume/do_goto genutzt;
    /// NONE bleibt fuer die Pruefung zugaenglich).
    pub fn set_mode(&mut self, mode: TaskType) -> TaskType {
        match mode {
            TaskType::ABORT => {
                self.active_task = ActiveTask::Abort;
                self.mode = TaskType::ABORT;
            }
            TaskType::ORDERED => {
                if self.ordered_task.task_size() != 0 {
                    self.active_task = ActiveTask::Ordered;
                    self.mode = TaskType::ORDERED;
                }
            }
            TaskType::GOTO => {
                if self.goto_task.get_active_task_point().is_some() {
                    self.active_task = ActiveTask::Goto;
                    self.mode = TaskType::GOTO;
                }
            }
            TaskType::NONE => {
                self.active_task = ActiveTask::None;
                self.mode = TaskType::NONE;
            }
        }
        self.mode
    }

    /// `GetActiveTask` (veränderbar, für den Prüftreiber: Abfragen der Aufgabe, die gerade aktiv ist).
    pub fn active_mut(&mut self) -> Option<&mut dyn AbstractTask> {
        match self.active_task {
            ActiveTask::None => None,
            ActiveTask::Ordered => Some(&mut self.ordered_task),
            ActiveTask::Abort => Some(&mut self.abort_task),
            ActiveTask::Goto => Some(&mut self.goto_task),
        }
    }

    fn active_ref(&self) -> Option<&dyn AbstractTask> {
        match self.active_task {
            ActiveTask::None => None,
            ActiveTask::Ordered => Some(&self.ordered_task),
            ActiveTask::Abort => Some(&self.abort_task),
            ActiveTask::Goto => Some(&self.goto_task),
        }
    }

    /// `SetActiveTaskPoint`: je nach Aufgabe die eigene Umsetzung.
    pub fn set_active_task_point(&mut self, index: u32) {
        match self.active_task {
            ActiveTask::None => {}
            ActiveTask::Ordered => self.ordered_task.set_active_task_point(index),
            ActiveTask::Abort => self.abort_task.abort_mut().set_active_task_point(index),
            ActiveTask::Goto => self.goto_task.set_active_task_point(index),
        }
    }

    pub fn get_active_task_point_index(&self) -> u32 {
        match self.active_ref() {
            Some(t) => t.get_active_task_point_index(),
            None => 0,
        }
    }

    pub fn increment_active_task_point(&mut self, offset: i32) {
        if self.active_task != ActiveTask::None {
            let i = self.get_active_task_point_index();
            if (i as i32).wrapping_add(offset) < 0 {
                // prevent wrap-around
                if self.mode == TaskType::ORDERED {
                    self.ordered_task.rotate_optional_starts();
                } else {
                    self.set_active_task_point(0);
                }
            } else {
                self.set_active_task_point(i.wrapping_add(offset as u32));
            }
        }
    }

    fn update_common_stats_times(&mut self, state: &AircraftState) {
        if self.ordered_task.task_size() > 1 {
            let task_stats = self.ordered_task.get_stats();

            self.common_stats.aat_time_remaining = self.ordered_task.get_ordered_task_settings().aat_min_time
                - task_stats.total.time_elapsed;

            // TaskManager.cpp:126/127: aat_min_time + optimise_targets_margin
            // ist duration<unsigned> und laeuft bei Ueberlauf um.
            let aat_time = (self.ordered_task.get_ordered_task_settings().aat_min_time as u32)
                .wrapping_add(self.task_behaviour.optimise_targets_margin as u32)
                as f64;

            if aat_time > 0.0 {
                self.common_stats.aat_speed_max = task_stats.distance_max / aat_time;
                self.common_stats.aat_speed_min = task_stats.distance_min / aat_time;
                self.common_stats.aat_speed_target = task_stats.total.planned.get_distance() / aat_time;
            } else {
                self.common_stats.aat_speed_max = -1.0;
                self.common_stats.aat_speed_min = -1.0;
                self.common_stats.aat_speed_target = -1.0;
            }

            let start_constraints = &self.ordered_task.get_ordered_task_settings().start_constraints;
            self.common_stats.start_open_time_span = start_constraints.open_time_span;
            self.common_stats.pev_start = start_constraints.pev_start;
            self.common_stats.pev_open = start_constraints.pev_open;
            self.common_stats.pev_closed = start_constraints.pev_closed;
            let start_max_height = start_constraints.max_height as f64
                + if start_constraints.max_height_ref == AltitudeReference::MSL {
                    0.0
                } else {
                    self.ordered_task.get_point(0).elevation()
                };
            if start_max_height > 0.0 && state.location.is_valid() && state.flying {
                if !self.common_stats.time_under_start_max_height.is_defined()
                    && state.altitude < start_max_height
                {
                    self.common_stats.time_under_start_max_height = state.time;
                }
                if state.altitude > start_max_height {
                    self.common_stats.time_under_start_max_height = TimeStamp::undefined();
                }
            } else {
                self.common_stats.time_under_start_max_height = TimeStamp::undefined();
            }

            self.ordered_task.update_summary(&mut self.common_stats.ordered_summary);
        } else {
            self.common_stats.reset_task();
        }
    }

    fn update_common_stats_waypoints(&mut self, state: &AircraftState) {
        self.common_stats.vector_home = if state.location.is_valid() {
            self.abort_task.abort().get_home_vector(state)
        } else {
            GeoVector::invalid()
        };
        self.common_stats.landable_reachable = self.abort_task.abort().has_reachable_landable();
    }

    pub fn update_common_stats_task(&mut self) {
        self.common_stats.task_type = self.mode;

        let valid = self.active_ref().map(|t| t.get_stats().task_valid).unwrap_or(false);
        if valid {
            let (n1, p1, n2, p2) = match self.active_task {
                ActiveTask::Ordered => (
                    self.ordered_task.is_valid_task_point(1),
                    self.ordered_task.is_valid_task_point(-1),
                    self.ordered_task.is_valid_task_point(2),
                    self.ordered_task.is_valid_task_point(-2),
                ),
                ActiveTask::Abort => (
                    self.abort_task.abort().is_valid_task_point(1),
                    self.abort_task.abort().is_valid_task_point(-1),
                    self.abort_task.abort().is_valid_task_point(2),
                    self.abort_task.abort().is_valid_task_point(-2),
                ),
                // None ist hier unmoeglich: active_ref() waere None, valid also false (C++ :185 `active_task &&`)
                ActiveTask::Goto | ActiveTask::None => (
                    self.goto_task.is_valid_task_point(1),
                    self.goto_task.is_valid_task_point(-1),
                    self.goto_task.is_valid_task_point(2),
                    self.goto_task.is_valid_task_point(-2),
                ),
            };
            self.common_stats.active_has_next = n1;
            self.common_stats.active_has_previous = p1;
            self.common_stats.next_is_last = n1 && !n2;
            self.common_stats.previous_is_first = p1 && !p2;
        } else {
            self.common_stats.active_has_next = false;
            self.common_stats.active_has_previous = false;
            self.common_stats.next_is_last = false;
            self.common_stats.previous_is_first = false;
        }
    }

    fn update_common_stats_polar(&mut self, state: &AircraftState) {
        if !state.location.is_valid() || !self.glide_polar.is_valid() {
            return;
        }

        self.common_stats.current_risk_mc = self
            .glide_polar
            .get_risk_mc(state.working_band_fraction, self.task_behaviour.risk_gamma);

        let mut risk_polar = self.glide_polar.clone();
        risk_polar.set_mc(self.common_stats.current_risk_mc);

        let solution = self.get_stats().current_leg.solution_remaining.clone();
        self.common_stats.v_block = self.glide_polar.speed_to_fly_state(state, &solution, true);

        // note right now we only use risk mc for dolphin speeds
        self.common_stats.v_dolphin = risk_polar.speed_to_fly_state(state, &solution, false);
    }

    fn update_common_stats(&mut self, state: &AircraftState) {
        self.update_common_stats_times(state);
        self.update_common_stats_task();
        self.update_common_stats_waypoints(state);
        self.update_common_stats_polar(state);
    }

    pub fn update(&mut self, state: &AircraftState, state_last: &AircraftState) -> bool {
        let mut retval = false;

        if state_last.time.is_defined() && state.time.is_defined() && state_last.time > state.time {
            // time warp
            self.reset();
        }

        if self.ordered_task.task_size() > 1 {
            // always update ordered task
            retval |= self.ordered_task.update(state, state_last, &self.glide_polar);
        }

        // inform the abort task whether it is running as the task or not
        self.abort_task
            .abort_mut()
            .set_active(self.active_task == ActiveTask::Abort);

        // and tell it where the task destination is (if any)
        let mut destination = state.location;

        if self.task_behaviour.abort_task_mode == AbortTaskMode::HOME {
            if let Some(home) = self.abort_task.abort().get_home() {
                destination = home.location;
            }
        } else if self.task_behaviour.abort_task_mode == AbortTaskMode::TASK
            && let Some(twp) = self.ordered_task.get_active_task_point() {
                destination = twp.get_location_remaining();
            }

        self.abort_task.set_task_destination(&destination);

        let reach = match self.task_behaviour.route_planner.reach_polar_mode {
            RoutePolar::TASK => &self.glide_polar,
            RoutePolar::SAFETY => &self.safety_polar,
        };
        retval |= self.abort_task.update(state, state_last, reach);

        if self.active_task == ActiveTask::Goto {
            // update mode task for any that have not yet run
            retval |= self.goto_task.update(state, state_last, &self.glide_polar);
        }

        self.update_common_stats(state);

        retval
    }

    pub fn update_idle(&mut self, state: &AircraftState) -> bool {
        let mut retval = false;

        match self.active_task {
            ActiveTask::None => {}
            ActiveTask::Ordered => {
                retval |= self.ordered_task.update_idle(state, &self.glide_polar);
            }
            ActiveTask::Abort => {
                let polar = match self.task_behaviour.route_planner.reach_polar_mode {
                    RoutePolar::TASK => &self.glide_polar,
                    RoutePolar::SAFETY => &self.safety_polar,
                };
                retval |= self.abort_task.update_idle(state, polar);
            }
            ActiveTask::Goto => {
                retval |= self.goto_task.update_idle(state, &self.glide_polar);
            }
        }

        retval
    }

    pub fn get_stats(&self) -> &TaskStats {
        match self.active_ref() {
            Some(t) => t.get_stats(),
            None => &self.null_stats,
        }
    }

    pub fn do_goto(&mut self, wp: WaypointPtr) -> bool {
        if self.goto_task.do_goto(wp) {
            self.set_mode(TaskType::GOTO);
            true
        } else {
            false
        }
    }

    pub fn check_task(&self) -> bool {
        match self.active_ref() {
            Some(t) => !is_error(t.check_task()),
            None => false,
        }
    }

    pub fn check_ordered_task(&self) -> bool {
        !is_error(self.ordered_task.check_task())
    }

    pub fn set_factory(&mut self, factory: TaskFactoryType) {
        self.ordered_task.set_factory(factory);
    }

    pub fn get_factory_type(&self) -> TaskFactoryType {
        self.ordered_task.get_factory_type()
    }

    pub fn reset(&mut self) {
        AbstractTask::reset(&mut self.ordered_task);
        AbstractTask::reset(&mut self.goto_task);
        AbstractTask::reset(&mut self.abort_task);
        self.common_stats.reset();
        self.glide_polar.set_cruise_efficiency(1.0);
    }

    pub fn random_point_in_task(&self, index: u32, mag: f64) -> GeoPoint {
        if self.active_task == ActiveTask::Ordered && (index as usize) < self.ordered_task.get_points().len() {
            return self
                .ordered_task
                .get_task_point(index as usize)
                .oz
                .borrow()
                .get_random_point_in_sector(mag);
        }

        match self.active_task {
            ActiveTask::None => {}
            ActiveTask::Ordered => {
                if index <= self.ordered_task.task_size()
                    && let Some(tp) = self.ordered_task.get_active_task_point() {
                        return tp.get_location();
                    }
            }
            ActiveTask::Abort => {
                if index <= self.abort_task.abort().task_size()
                    && let Some(tp) = self.abort_task.abort().get_active_task_point() {
                        return tp.get_location();
                    }
            }
            ActiveTask::Goto => {
                if index <= self.goto_task.task_size()
                    && let Some(tp) = self.goto_task.get_active_task_point() {
                        return tp.get_location();
                    }
            }
        }
        GeoPoint::invalid()
    }

    pub fn set_glide_polar(&mut self, glide_polar: &GlidePolar) {
        self.glide_polar = glide_polar.clone();

        self.safety_polar = self.glide_polar.clone();
        self.safety_polar.set_mc(self.task_behaviour.safety_mc);
    }

    pub fn update_auto_mc(&mut self, state_now: &AircraftState, fallback_mc: f64) -> bool {
        if !state_now.location.is_valid() {
            return false;
        }

        let used = match self.active_task {
            ActiveTask::None => false,
            ActiveTask::Ordered => {
                self.ordered_task
                    .update_auto_mc(&mut self.glide_polar, state_now, fallback_mc)
            }
            ActiveTask::Abort => {
                self.abort_task
                    .update_auto_mc(&mut self.glide_polar, state_now, fallback_mc)
            }
            ActiveTask::Goto => {
                self.goto_task
                    .update_auto_mc(&mut self.glide_polar, state_now, fallback_mc)
            }
        };
        if used {
            return true;
        }

        if !self.task_behaviour.is_auto_mc_cruise_enabled() {
            return false;
        }

        if fallback_mc > 0.0 {
            self.glide_polar.set_mc(fallback_mc);
            return true;
        }

        false
    }

    pub fn get_location_target(&self, index: u32) -> GeoPoint {
        match self.ordered_task.get_aat_task_point(index as usize) {
            Some(ap) => ap.get_target_location(),
            None => GeoPoint::invalid(),
        }
    }

    pub fn target_is_locked(&self, index: u32) -> bool {
        match self.ordered_task.get_aat_task_point(index as usize) {
            Some(ap) => ap.is_target_locked(),
            None => false,
        }
    }

    pub fn set_target(&mut self, index: u32, loc: GeoPoint, override_lock: bool) -> bool {
        if !self.check_ordered_task() {
            return false;
        }
        if let Some(ap) = self.ordered_task.get_aat_task_point(index as usize) {
            ap.set_target(loc, override_lock);
        }
        true
    }

    pub fn set_target_rar(&mut self, index: u32, rar: RangeAndRadial) -> bool {
        if !self.check_ordered_task() {
            return false;
        }
        if let Some(ap) = self.ordered_task.get_aat_task_point(index as usize) {
            ap.set_target_range_radial(rar, &self.ordered_task.get_task_projection().projection);
        }
        true
    }

    pub fn target_lock(&mut self, index: u32, do_lock: bool) -> bool {
        if !self.check_ordered_task() {
            return false;
        }
        if let Some(ap) = self.ordered_task.get_aat_task_point(index as usize) {
            ap.lock_target(do_lock);
        }
        true
    }

    pub fn clone_ordered(&self, tb: &TaskBehaviour) -> OrderedTask {
        self.ordered_task.clone_task(tb)
    }

    pub fn commit(&mut self, other: &OrderedTask) -> bool {
        let retval = self.ordered_task.commit(other);

        if other.task_size() != 0 {
            // if valid, resume the task
            match self.mode {
                TaskType::NONE => {
                    self.set_mode(TaskType::ORDERED); // set mode first
                    self.set_active_task_point(0); // then set tp
                }
                TaskType::GOTO | TaskType::ABORT => {
                    // resume on load
                    self.set_mode(TaskType::ORDERED);
                }
                TaskType::ORDERED => {
                    self.increment_active_task_point(0); // ensure tp is within size
                }
            }
        } else if self.mode == TaskType::ORDERED {
            self.set_active_task_point(0); // reset tp of ordered task so will be zero on next load if valid
            self.set_mode(TaskType::NONE);
        }

        retval
    }

    pub fn set_intersection_test(&mut self, test: Option<Rc<dyn AbortIntersectionTest>>) {
        self.abort_task.abort_mut().set_intersection_test(test);
    }

    pub fn takeoff_autotask(&mut self, loc: &GeoPoint, terrain_alt: f64) {
        // create a goto task on takeoff
        if self.active_task == ActiveTask::None && self.goto_task.takeoff_autotask(loc, terrain_alt) {
            self.set_mode(TaskType::GOTO);
        }
    }

    pub fn reset_task(&mut self) {
        match self.active_task {
            ActiveTask::None => return,
            ActiveTask::Ordered => AbstractTask::reset(&mut self.ordered_task),
            ActiveTask::Abort => AbstractTask::reset(&mut self.abort_task),
            ActiveTask::Goto => AbstractTask::reset(&mut self.goto_task),
        }
        self.update_common_stats_task();
    }

}
