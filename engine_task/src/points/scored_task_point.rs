// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use std::rc::Rc;

use engine_glide::AircraftState;
use geo_core::flat::FlatProjection;
use geo_core::GeoPoint;

use crate::observation_zones::Boundary;
use super::SampledTaskPoint;

pub trait ScoredTaskPointHooks {
    fn check_enter_transition(&self, now: &AircraftState, last: &AircraftState) -> bool;
    fn check_exit_transition(&self, now: &AircraftState, last: &AircraftState) -> bool;
    fn entry_precondition(&self) -> bool {
        true
    }
    fn score_last_exit(&self) -> bool {
        false
    }
    fn score_first_entry(&self) -> bool {
        false
    }
}

#[derive(Clone)]
pub struct ScoredTaskPoint {
    pub(crate) sampled: SampledTaskPoint,
    pub(crate) entered_state: AircraftState,
    pub(crate) exited_state: AircraftState,
    pub(crate) hooks: Rc<dyn ScoredTaskPointHooks>,
}

impl ScoredTaskPoint {

    pub fn new_with_hooks(
        location: GeoPoint,
        is_scored: bool,
        hooks: Rc<dyn ScoredTaskPointHooks>,
    ) -> Self {
        let mut entered_state = AircraftState::blank();
        let mut exited_state = AircraftState::blank();
        entered_state.reset_time();
        exited_state.reset_time();

        Self {
            sampled: SampledTaskPoint::new(location, is_scored),
            entered_state,
            exited_state,
            hooks,
        }
    }

    pub fn get_location_remaining(&self) -> GeoPoint {
        self.sampled.get_location_min()
    }

    pub fn has_entered(&self) -> bool {
        self.entered_state.has_time()
    }

    pub fn get_entered_state(&self) -> &AircraftState {
        &self.entered_state
    }

    pub fn reset(&mut self) {
        self.sampled.reset();
        self.entered_state.reset_time();
        self.exited_state.reset_time();
    }

    pub fn has_exited(&self) -> bool {
        self.exited_state.has_time()
    }

    pub fn get_exited_state(&self) -> &AircraftState {
        &self.exited_state
    }

    pub fn get_scored_state(&self) -> &AircraftState {
        if self.has_exited() && self.hooks.score_last_exit() {
            &self.exited_state
        } else {
            &self.entered_state
        }
    }

    pub fn transition_enter(&mut self, now: &AircraftState, last: &AircraftState) -> bool {
        if !self.hooks.check_enter_transition(now, last) {
            return false;
        }

        if self.hooks.entry_precondition()
            && (!self.hooks.score_first_entry() || !self.has_entered())
        {
            self.entered_state = *now;
        }

        true
    }

    pub fn transition_exit(
        &mut self,
        now: &AircraftState,
        last: &AircraftState,
        projection: &FlatProjection,
    ) -> bool {
        if !self.hooks.check_exit_transition(now, last) {
            return false;
        }

        if self.hooks.score_last_exit() {
            self.sampled.clear_sample_all_but_last(last, projection);
        }

        self.exited_state = *last;
        true
    }

    pub fn get_location_scored(&self) -> GeoPoint {
        if self.sampled.is_boundary_scored() || !self.has_entered() {
            self.sampled.get_location_min()
        } else {
            self.sampled.get_location()
        }
    }

    pub fn get_location_travelled(&self) -> GeoPoint {
        self.sampled.get_location_min()
    }

    pub fn get_location_max_total(&self) -> GeoPoint {
        self.sampled.get_location_max_total()
    }

    pub fn get_location_max(&self) -> GeoPoint {
        self.sampled.get_location_max()
    }

    pub fn get_location_min(&self) -> GeoPoint {
        self.sampled.get_location_min()
    }

    pub fn has_sampled(&self) -> bool {
        self.sampled.has_sampled()
    }

    pub fn get_boundary_points(&self) -> &geo_core::SearchPointVector {
        self.sampled.get_boundary_points()
    }

    pub fn get_nominal_points(&self) -> &geo_core::SearchPointVector {
        self.sampled.get_nominal_points()
    }

    pub fn is_boundary_scored(&self) -> bool {
        self.sampled.is_boundary_scored()
    }

    pub fn set_past(&self, past: bool) {
        self.sampled.set_past(past);
    }

    pub fn update_oz(&mut self, projection: &FlatProjection, boundary: &Boundary) {
        self.sampled.update_oz(projection, boundary);
    }
}
