// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::stats::{DistanceStat, TaskStats};
use crate::computer::TaskStatsComputer;
use crate::ordered::validation_error::{is_error, TaskValidationErrorSet};
use crate::task_behaviour::TaskBehaviour;
use crate::task_events::TaskEvents;
use crate::task_type::TaskType;
use basis_core::TimeStamp;
use engine_glide::util::gradient::angle_to_gradient;
use engine_glide::{AircraftState, GlidePolar, GlideResult};
use geo_core::{GeoPoint, GeoVector};
use math_core::Filter;
use std::cell::RefCell;
use std::rc::Rc;

/// Gemeinsamer Zustand von `AbstractTask`.
pub struct AbstractTaskBase {
    pub task_type: TaskType,
    pub active_task_point: u32,
    pub stats: TaskStats,
    pub stats_computer: TaskStatsComputer,
    pub task_events: Option<Rc<RefCell<dyn TaskEvents>>>,
    pub task_behaviour: TaskBehaviour,
    pub force_full_update: bool,
    mc_lpf: Filter,
    ce_lpf: Filter,
    em_lpf: Filter,
    mc_lpf_valid: bool,
}

impl AbstractTaskBase {
    pub fn new(task_type: TaskType, tb: &TaskBehaviour) -> Self {
        let mut base = Self {
            task_type,
            active_task_point: 0,
            stats: TaskStats::default(),
            stats_computer: TaskStatsComputer::new(),
            task_events: None,
            task_behaviour: tb.clone(),
            force_full_update: true,
            mc_lpf: Filter::with_params(8.0, true),
            ce_lpf: Filter::with_params(60.0, true),
            em_lpf: Filter::with_params(60.0, true),
            mc_lpf_valid: false,
        };
        base.stats.reset();
        base.stats_computer.reset(&mut base.stats);
        base
    }

    pub fn set_task_events(&mut self, events: Rc<RefCell<dyn TaskEvents>>) {
        self.task_events = Some(events);
    }

    pub fn set_task_behaviour(&mut self, tb: &TaskBehaviour) {
        self.task_behaviour = tb.clone();
    }

    pub fn reset_auto_mc(&mut self) {
        self.mc_lpf_valid = false;
    }

    /// `AbstractTask::Reset` (nur der Basisanteil).
    pub fn reset(&mut self) {
        self.reset_auto_mc();
        self.ce_lpf.reset(1.0);
        self.stats.reset();
        self.stats_computer.reset(&mut self.stats);
        self.force_full_update = true;
    }
}

fn copy_stat(stat: &mut DistanceStat, solution: &GlideResult) {
    if solution.is_defined() {
        stat.set_distance(solution.vector.distance);
    } else {
        stat.reset();
    }
}

/// `AbstractTask` (Engine/Task/AbstractTask.hpp).
pub trait AbstractTask {
    fn base(&self) -> &AbstractTaskBase;
    fn base_mut(&mut self) -> &mut AbstractTaskBase;

    fn get_type(&self) -> TaskType {
        self.base().task_type
    }

    fn get_active_task_point_index(&self) -> u32 {
        self.base().active_task_point
    }

    fn get_stats(&self) -> &TaskStats {
        &self.base().stats
    }

    fn task_started(&self, _soft: bool) -> bool {
        true
    }

    fn check_task(&self) -> TaskValidationErrorSet;

    /// Angaben des aktiven Punkts fuer `location`: (location_remaining,
    /// vector_remaining, next_leg_vector, elevation); `None` ohne aktiven Punkt.
    fn active_point_info(&self, location: &GeoPoint) -> Option<(GeoPoint, GeoVector, GeoVector, f64)>;

    fn update_sample(
        &mut self,
        state_now: &AircraftState,
        glide_polar: &GlidePolar,
        full_update: bool,
    ) -> bool;
    fn check_transitions(&mut self, state_now: &AircraftState, state_last: &AircraftState) -> bool;
    fn calc_best_mc(
        &self,
        state_now: &AircraftState,
        glide_polar: &GlidePolar,
        best: &mut f64,
    ) -> bool;
    fn calc_required_glide(&self, state_now: &AircraftState, glide_polar: &GlidePolar) -> f64;

    fn calc_cruise_efficiency(
        &self,
        _state_now: &AircraftState,
        _glide_polar: &GlidePolar,
        val: &mut f64,
    ) -> bool {
        *val = 1.0;
        true
    }

    fn calc_effective_mc(
        &self,
        _state_now: &AircraftState,
        glide_polar: &GlidePolar,
        val: &mut f64,
    ) -> bool {
        *val = glide_polar.get_mc();
        true
    }

    fn calc_leg_gradient(&self, aircraft: &AircraftState) -> f64 {
        let (_, vector, _, elevation) = match self.active_point_info(&aircraft.location) {
            Some(i) => i,
            None => return 0.0,
        };
        let d = vector.distance;
        if d <= 0.0 {
            return 0.0;
        }
        (aircraft.altitude - elevation) / d
    }

    fn calc_gradient(&self, state_now: &AircraftState) -> f64;

    fn scan_total_start_time(&mut self) -> TimeStamp;
    fn scan_leg_start_time(&mut self) -> TimeStamp;
    fn scan_distance_nominal(&self) -> f64;
    fn scan_distance_planned(&mut self) -> f64;
    fn scan_distance_remaining(&mut self, reference: &GeoPoint) -> f64;
    fn scan_distance_scored(&mut self, reference: &GeoPoint) -> f64;
    fn scan_distance_travelled(&mut self, reference: &GeoPoint) -> f64;
    fn scan_distance_min_max(
        &mut self,
        reference: &GeoPoint,
        full: bool,
        dmin: &mut f64,
        dmax: &mut f64,
    );
    fn scan_distance_max_total(&mut self) -> f64;

    fn glide_solution_remaining(
        &mut self,
        state_now: &AircraftState,
        polar: &GlidePolar,
        total: &mut GlideResult,
        leg: &mut GlideResult,
    );
    fn glide_solution_travelled(
        &mut self,
        state_now: &AircraftState,
        glide_polar: &GlidePolar,
        total: &mut GlideResult,
        leg: &mut GlideResult,
    );
    #[allow(clippy::too_many_arguments)]
    fn glide_solution_planned(
        &mut self,
        state_now: &AircraftState,
        glide_polar: &GlidePolar,
        total: &mut GlideResult,
        leg: &mut GlideResult,
        total_remaining_effective: &mut DistanceStat,
        leg_remaining_effective: &mut DistanceStat,
        solution_remaining_total: &GlideResult,
        solution_remaining_leg: &GlideResult,
    );

    fn is_scored(&self) -> bool;

    /// `AbstractTask::Reset` (virtuell, Unterklassen ergaenzen).
    fn reset(&mut self);

    fn reset_auto_mc(&mut self) {
        self.base_mut().reset_auto_mc();
    }

    fn update_auto_mc(
        &mut self,
        glide_polar: &mut GlidePolar,
        state: &AircraftState,
        fallback_mc: f64,
    ) -> bool {
        if !self.base().task_behaviour.auto_mc {
            self.reset_auto_mc();
            return false;
        }

        let mut mc_found = 0.0;

        if self.base().task_behaviour.is_auto_mc_final_glide_enabled()
            && self.task_started(true)
            && self.base().stats.flight_mode_final_glide
        {
            if self.calc_best_mc(state, glide_polar, &mut mc_found) {
                let b = self.base_mut();
                if b.mc_lpf_valid {
                    b.stats.mc_best = std_max(b.mc_lpf.update(mc_found), 0.0);
                } else {
                    b.stats.mc_best = std_max(b.mc_lpf.reset(mc_found), 0.0);
                    b.mc_lpf_valid = true;
                }
            } else {
                self.base_mut().stats.mc_best = 0.0;
            }
            glide_polar.set_mc(self.base().stats.mc_best);
            true
        } else if self.base().task_behaviour.is_auto_mc_cruise_enabled() {
            if fallback_mc <= 0.0 {
                self.reset_auto_mc();
                return false;
            }
            self.base_mut().stats.mc_best = fallback_mc;
            glide_polar.set_mc(fallback_mc);
            true
        } else if self.task_started(true) {
            mc_found = 0.0;
            let b = self.base_mut();
            if b.mc_lpf_valid {
                b.stats.mc_best = std_max(b.mc_lpf.update(mc_found), 0.0);
            } else {
                b.stats.mc_best = std_max(b.mc_lpf.reset(mc_found), 0.0);
                b.mc_lpf_valid = true;
            }
            glide_polar.set_mc(b.stats.mc_best);
            true
        } else {
            self.reset_auto_mc();
            false
        }
    }

    fn update_idle(&mut self, state: &AircraftState, glide_polar: &GlidePolar) -> bool {
        self.update_idle_base(state, glide_polar)
    }

    /// `AbstractTask::UpdateIdle` (Basisanteil, von Unterklassen aufrufbar).
    fn update_idle_base(&mut self, state: &AircraftState, glide_polar: &GlidePolar) -> bool {
        let valid = state.location.is_valid() && glide_polar.is_valid();

        if self.base().stats.start.has_started()
            && self.base().task_behaviour.calc_cruise_efficiency
            && valid
        {
            // [[gnu::pure]] an CalcCruiseEfficiency: der Maschinencode (clang -O2,
            // UpdateIdle) nimmt an, `val` bleibe unveraendert, und uebergibt dem
            // Tiefpass die Vorbelegung 1.0 statt des berechneten Werts
            // (otool AbstractTask::UpdateIdle: fmov d0,#1.0 vor ce_lpf.Update).
            let mut val = 1.0;
            if self.calc_cruise_efficiency(state, glide_polar, &mut val) {
                let b = self.base_mut();
                b.stats.cruise_efficiency = std_max(b.ce_lpf.update(1.0), 0.0);
            }
        } else {
            let b = self.base_mut();
            b.stats.cruise_efficiency = b.ce_lpf.reset(1.0);
        }

        if self.base().stats.start.has_started()
            && self.base().task_behaviour.calc_effective_mc
            && valid
        {
            // wie oben ([[gnu::pure]] an CalcEffectiveMC): Tiefpass bekommt die Vorbelegung
            let mut val = glide_polar.get_mc();
            if self.calc_effective_mc(state, glide_polar, &mut val) {
                let b = self.base_mut();
                b.stats.effective_mc = std_max(b.em_lpf.update(glide_polar.get_mc()), 0.0);
            }
        } else {
            let b = self.base_mut();
            b.stats.effective_mc = b.em_lpf.reset(glide_polar.get_mc());
        }

        if self.base().task_behaviour.calc_glide_required && valid {
            self.update_stats_glide(state, glide_polar);
        } else {
            self.base_mut().stats.glide_required = 0.0;
        }

        false
    }

    fn update_stats_distances(&mut self, location: &GeoPoint, full_update: bool) {
        let remaining = self.scan_distance_remaining(location);
        self.base_mut().stats.total.remaining.set_distance(remaining);

        let active = self
            .active_point_info(location)
            .map(|(loc, vec, next, _)| (loc, vec, next));
        {
            let leg = &mut self.base_mut().stats.current_leg;
            match active {
                Some((loc, vec, next)) => {
                    leg.location_remaining = loc;
                    leg.vector_remaining = vec;
                    leg.next_leg_vector = next;
                }
                None => {
                    leg.location_remaining = GeoPoint::invalid();
                    leg.vector_remaining = GeoVector::invalid();
                    leg.next_leg_vector = GeoVector::invalid();
                }
            }
        }

        if full_update {
            let nominal = self.scan_distance_nominal();
            self.base_mut().stats.distance_nominal = nominal;
            let max_total = self.scan_distance_max_total();
            self.base_mut().stats.distance_max_total = max_total;
        }

        let mut dmin = self.base().stats.distance_min;
        let mut dmax = self.base().stats.distance_max;
        self.scan_distance_min_max(location, full_update, &mut dmin, &mut dmax);
        self.base_mut().stats.distance_min = dmin;
        self.base_mut().stats.distance_max = dmax;

        let travelled = self.scan_distance_travelled(location);
        self.base_mut().stats.total.travelled.set_distance(travelled);
        let planned = self.scan_distance_planned();
        self.base_mut().stats.total.planned.set_distance(planned);

        if self.is_scored() {
            if !self.base().stats.start.has_started() {
                self.base_mut().stats.distance_scored = 0.0;
            } else if !self.base().stats.task_finished {
                let scored = self.scan_distance_scored(location);
                self.base_mut().stats.distance_scored = scored;
            }
        } else {
            self.base_mut().stats.distance_scored = 0.0;
        }
    }

    fn update_glide_solutions(&mut self, state: &AircraftState, glide_polar: &GlidePolar) {
        {
            let mut total = self.base().stats.total.solution_remaining.clone();
            let mut leg = self.base().stats.current_leg.solution_remaining.clone();
            self.glide_solution_remaining(state, glide_polar, &mut total, &mut leg);
            let b = self.base_mut();
            b.stats.total.solution_remaining = total;
            b.stats.current_leg.solution_remaining = leg;
        }

        if glide_polar.get_mc() > 0.0 {
            let mut polar_mc0 = glide_polar.clone();
            polar_mc0.set_mc(0.0);
            let mut total = self.base().stats.total.solution_mc0.clone();
            let mut leg = self.base().stats.current_leg.solution_mc0.clone();
            self.glide_solution_remaining(state, &polar_mc0, &mut total, &mut leg);
            let b = self.base_mut();
            b.stats.total.solution_mc0 = total;
            b.stats.current_leg.solution_mc0 = leg;
        } else {
            let b = self.base_mut();
            b.stats.total.solution_mc0 = b.stats.total.solution_remaining.clone();
            b.stats.current_leg.solution_mc0 = b.stats.current_leg.solution_remaining.clone();
        }

        if self.base().stats.total.solution_remaining.is_defined()
            && self.base().stats.current_leg.solution_remaining.is_defined()
        {
            let b = self.base_mut();
            let ss = b.stats.total.solution_remaining.instant_speed(
                state,
                &b.stats.current_leg.solution_remaining,
                glide_polar,
            );
            b.stats.inst_speed_fast = b.stats_computer.inst_speed_fast.update(ss);
            b.stats.inst_speed_slow = b.stats_computer.inst_speed_slow.update(ss);
        } else {
            let b = self.base_mut();
            b.stats.inst_speed_fast = -1.0;
            b.stats.inst_speed_slow = -1.0;
        }

        {
            let mut total = self.base().stats.total.solution_travelled.clone();
            let mut leg = self.base().stats.current_leg.solution_travelled.clone();
            self.glide_solution_travelled(state, glide_polar, &mut total, &mut leg);
            let b = self.base_mut();
            b.stats.total.solution_travelled = total;
            b.stats.current_leg.solution_travelled = leg;
        }

        {
            let mut total = self.base().stats.total.solution_planned.clone();
            let mut leg = self.base().stats.current_leg.solution_planned.clone();
            let mut total_eff = self.base().stats.total.remaining_effective.clone();
            let mut leg_eff = self.base().stats.current_leg.remaining_effective.clone();
            let rem_total = self.base().stats.total.solution_remaining.clone();
            let rem_leg = self.base().stats.current_leg.solution_remaining.clone();
            self.glide_solution_planned(
                state,
                glide_polar,
                &mut total,
                &mut leg,
                &mut total_eff,
                &mut leg_eff,
                &rem_total,
                &rem_leg,
            );
            let b = self.base_mut();
            b.stats.total.solution_planned = total;
            b.stats.current_leg.solution_planned = leg;
            b.stats.total.remaining_effective = total_eff;
            b.stats.current_leg.remaining_effective = leg_eff;
        }

        {
            let b = self.base_mut();
            let rem = b.stats.current_leg.solution_remaining.clone();
            copy_stat(&mut b.stats.current_leg.remaining, &rem);
            let trav = b.stats.current_leg.solution_travelled.clone();
            copy_stat(&mut b.stats.current_leg.travelled, &trav);
            let plan = b.stats.current_leg.solution_planned.clone();
            copy_stat(&mut b.stats.current_leg.planned, &plan);
        }

        let g_total = angle_to_gradient(self.calc_gradient(state));
        let g_leg = angle_to_gradient(self.calc_leg_gradient(state));
        let b = self.base_mut();
        b.stats.total.gradient = g_total;
        b.stats.current_leg.gradient = g_leg;
    }

    fn update(
        &mut self,
        state: &AircraftState,
        state_last: &AircraftState,
        glide_polar: &GlidePolar,
    ) -> bool {
        let active_index = self.get_active_task_point_index();
        self.base_mut().stats.active_index = active_index;
        let valid = !is_error(self.check_task());
        self.base_mut().stats.task_valid = valid;

        let full_update = (state.location.is_valid()
            && state_last.location.is_valid()
            && self.check_transitions(state, state_last))
            || self.base().force_full_update;
        self.base_mut().force_full_update = false;

        self.update_stats_distances(&state.location, full_update);
        self.update_glide_solutions(state, glide_polar);
        self.update_stats_times(state.time);

        let sample_updated =
            state.location.is_valid() && self.update_sample(state, glide_polar, full_update);

        self.update_stats_speeds(state.time);
        self.update_flight_mode();

        // C++ `assert(!force_full_update)`: AbortTask::UpdateSample setzt das Flag erst im Update (Release: NDEBUG, kein Abbruch)

        sample_updated || full_update
    }

    fn update_stats_speeds(&mut self, time: TimeStamp) {
        let b = self.base_mut();
        if !b.stats.task_finished {
            b.stats_computer.total.calc_speeds(&mut b.stats.total, time);
            b.stats_computer
                .current_leg
                .calc_speeds(&mut b.stats.current_leg, time);
        }
        b.stats_computer.compute_window(time, &mut b.stats);
    }

    fn update_stats_glide(&mut self, state: &AircraftState, glide_polar: &GlidePolar) {
        let g = angle_to_gradient(self.calc_required_glide(state, glide_polar));
        self.base_mut().stats.glide_required = g;
    }

    fn update_stats_times(&mut self, time: TimeStamp) {
        if !self.base().stats.task_finished {
            let leg_start = self.scan_leg_start_time();
            self.base_mut()
                .stats
                .current_leg
                .set_times(0.0, leg_start, time);

            let until_start_s = if self.get_type() == TaskType::ORDERED
                && self.get_active_task_point_index() == 0
            {
                self.base().stats.current_leg.time_remaining_now
            } else {
                0.0
            };
            let total_start = self.scan_total_start_time();
            self.base_mut()
                .stats
                .total
                .set_times(until_start_s, total_start, time);
        }
    }

    fn update_flight_mode(&mut self) {
        let b = self.base_mut();
        b.stats.calc_flight_mode(&b.task_behaviour);
    }
}

/// Exakt wie C++ std::max(a, b): bei Gleichheit, +-0 und NaN in a der erste Wert.
#[inline]
fn std_max(a: f64, b: f64) -> f64 {
    if a < b { b } else { a }
}
