// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Engine/Airspace/AirspaceWarningManager.{hpp,cpp}

use std::rc::Rc;

use engine_glide::{AircraftState, AircraftStateFilter, FloatDuration, GlidePolar};
use engine_task::TaskStats;
use geo_core::flat::FlatProjection;
use geo_core::{GeoPoint, GeoVector};

use crate::abstract_airspace::{altitude_state, AbstractAirspace};
use crate::aircraft_performance::AirspaceAircraftPerformance;
use crate::airspace::AirspacePtr;
use crate::airspaces::Airspaces;
use crate::intercept_solution::AirspaceInterceptSolution;
use crate::serial::Serial;
use crate::visitor::{AirspaceIntersectionVisitor, AirspaceVisitor, IntersectionVisitorBase};
use crate::warning::{AirspaceWarning, Duration, WarningState};
use crate::warning_config::AirspaceWarningConfig;

const CRUISE_FILTER_FACT: f64 = 0.5;

/// C++ std::max(a, b): liefert b nur, wenn a < b.
fn std_max(a: f64, b: f64) -> f64 {
    if a < b { b } else { a }
}

/// C++ std::min(a, b): liefert b nur, wenn b < a.
fn std_min(a: f64, b: f64) -> f64 {
    if b < a { b } else { a }
}

/// `std::list<AirspaceWarning>`: Einfügen nur hinten, Löschen im Lauf, stabile Sortierung.
pub type AirspaceWarningList = Vec<AirspaceWarning>;

pub struct AirspaceWarningManager<'a> {
    config: AirspaceWarningConfig,
    airspaces: &'a Airspaces,
    prediction_time_glide: FloatDuration,
    prediction_time_filter: FloatDuration,
    cruise_filter: AircraftStateFilter,
    circling_filter: AircraftStateFilter,
    warnings: AirspaceWarningList,
    serial: Serial,
}

fn find_warning(warnings: &AirspaceWarningList, airspace: &AirspacePtr) -> Option<usize> {
    warnings.iter().position(|w| Rc::ptr_eq(&w.get_airspace_ptr(), airspace))
}

/// AirspaceIntersectionWarningVisitor (lokale Klasse in AirspaceWarningManager.cpp)
struct AirspaceIntersectionWarningVisitor<'v> {
    base: IntersectionVisitorBase,
    state: AircraftState,
    perf: &'v AirspaceAircraftPerformance,
    config: &'v AirspaceWarningConfig,
    warnings: &'v mut AirspaceWarningList,
    serial: &'v mut Serial,
    warning_state: WarningState,
    max_time: FloatDuration,
    found: bool,
    max_alt: f64,
    mode_inside: bool,
}

impl AirspaceIntersectionWarningVisitor<'_> {
    fn exclude_altitude(&self, airspace: &AbstractAirspace) -> bool {
        if self.max_alt <= 0.0 {
            return false;
        }
        airspace.get_base_altitude(&altitude_state(&self.state)) > self.max_alt
    }

    fn intersection(&mut self, airspace_ptr: AirspacePtr) {
        let solution: AirspaceInterceptSolution;
        let idx: Option<usize>;
        {
            let airspace = airspace_ptr.borrow();
            if !airspace.is_active() {
                return; // ignore inactive airspaces completely
            }
            if !(self.config.is_class_enabled(airspace.get_class_or_type())
                || self.config.is_class_enabled(airspace.get_type_or_class()))
                || self.exclude_altitude(&airspace)
            {
                return;
            }
            idx = find_warning(self.warnings, &airspace_ptr);
            if idx.is_some_and(|i| !self.warnings[i].is_state_accepted(self.warning_state)) {
                return;
            }
            solution = if self.mode_inside {
                airspace.intercept(&self.state, self.perf, &self.state.location, &self.state.location)
            } else {
                self.base.intercept(&airspace, &self.state, self.perf)
            };
        }
        if !solution.is_valid() {
            return;
        }
        if solution.elapsed_time > self.max_time {
            return;
        }
        let i = match idx {
            Some(i) => i,
            None => {
                // GetNewWarningPtr
                self.serial.increment();
                self.warnings.push(AirspaceWarning::new(airspace_ptr));
                self.warnings.len() - 1
            }
        };
        self.warnings[i].update_solution(self.warning_state, &solution);
        self.found = true;
    }
}

impl AirspaceVisitor for AirspaceIntersectionWarningVisitor<'_> {
    fn visit(&mut self, airspace: AirspacePtr) {
        self.intersection(airspace);
    }
}

impl AirspaceIntersectionVisitor for AirspaceIntersectionWarningVisitor<'_> {
    fn base(&mut self) -> &mut IntersectionVisitorBase {
        &mut self.base
    }
}

impl<'a> AirspaceWarningManager<'a> {
    #[allow(clippy::field_reassign_with_default)] // Ablauf wie C++
    pub fn new(config: &AirspaceWarningConfig, airspaces: &'a Airspaces) -> Self {
        let mut c = AirspaceWarningConfig::default();
        c.warning_time = Duration::MAX;
        let mut m = Self {
            config: c,
            airspaces,
            prediction_time_glide: 0.0,
            prediction_time_filter: 0.0,
            cruise_filter: AircraftStateFilter::new(),
            circling_filter: AircraftStateFilter::new(),
            warnings: Vec::new(),
            serial: Serial::default(),
        };
        m.set_config(config);
        m
    }

    pub fn get_projection(&self) -> &FlatProjection {
        self.airspaces.get_projection()
    }

    pub fn get_config(&self) -> &AirspaceWarningConfig {
        &self.config
    }

    pub fn set_config(&mut self, config: &AirspaceWarningConfig) {
        let modified_warning_time = config.warning_time != self.config.warning_time;
        self.config = *config;
        if modified_warning_time {
            let t = self.config.warning_time as f64;
            self.set_prediction_time_glide(t);
            self.set_prediction_time_filter(t);
        }
    }

    pub fn get_serial(&self) -> Serial {
        self.serial
    }

    pub fn reset(&mut self, state: &AircraftState) {
        self.serial.increment();
        self.warnings.clear();
        self.cruise_filter.reset(state);
        self.circling_filter.reset(state);
    }

    pub fn set_prediction_time_glide(&mut self, time: FloatDuration) {
        self.prediction_time_glide = time;
    }

    pub fn set_prediction_time_filter(&mut self, time: FloatDuration) {
        self.prediction_time_filter = time;
        self.cruise_filter
            .design(std_max(self.prediction_time_filter * CRUISE_FILTER_FACT, 10.0));
        self.circling_filter.design(std_max(self.prediction_time_filter, 10.0));
    }

    /// GetWarning: legt bei Bedarf einen neuen Eintrag hinten an.
    pub fn get_warning(&mut self, airspace: &AirspacePtr) -> &mut AirspaceWarning {
        if let Some(i) = find_warning(&self.warnings, airspace) {
            return &mut self.warnings[i];
        }
        // not found, create new entry
        self.serial.increment();
        self.warnings.push(AirspaceWarning::new(airspace.clone()));
        self.warnings.last_mut().unwrap()
    }

    pub fn get_warning_ptr(&mut self, airspace: &AirspacePtr) -> Option<&mut AirspaceWarning> {
        let i = find_warning(&self.warnings, airspace)?;
        Some(&mut self.warnings[i])
    }

    pub fn get_warning_ptr_const(&self, airspace: &AirspacePtr) -> Option<&AirspaceWarning> {
        let i = find_warning(&self.warnings, airspace)?;
        Some(&self.warnings[i])
    }

    pub fn get_new_warning_ptr(&mut self, airspace: &AirspacePtr) -> &mut AirspaceWarning {
        self.serial.increment();
        self.warnings.push(AirspaceWarning::new(airspace.clone()));
        self.warnings.last_mut().unwrap()
    }

    pub fn empty(&self) -> bool {
        self.warnings.is_empty()
    }

    pub fn clear(&mut self) {
        self.serial.increment();
        self.warnings.clear();
    }

    pub fn acknowledge_all(&mut self) {
        for w in self.warnings.iter_mut() {
            w.acknowledge_warning(true);
            w.acknowledge_inside(true);
        }
    }

    pub fn size(&self) -> usize {
        self.warnings.len()
    }

    pub fn iter(&self) -> std::slice::Iter<'_, AirspaceWarning> {
        self.warnings.iter()
    }

    pub fn acknowledge(&mut self, airspace: &AirspacePtr) {
        if let Some(w) = self.get_warning_ptr(airspace) {
            w.acknowledge();
        }
    }

    pub fn acknowledge_warning(&mut self, airspace: &AirspacePtr, set: bool) {
        self.get_warning(airspace).acknowledge_warning(set);
    }

    pub fn acknowledge_inside(&mut self, airspace: &AirspacePtr, set: bool) {
        self.get_warning(airspace).acknowledge_inside(set);
    }

    pub fn acknowledge_day(&mut self, airspace: &AirspacePtr, set: bool) {
        self.get_warning(airspace).acknowledge_day(set);
    }

    pub fn get_ack_day(&self, airspace: &AirspacePtr) -> bool {
        self.get_warning_ptr_const(airspace).is_some_and(|w| w.get_ack_day())
    }

    pub fn is_active(&self, airspace: &AirspacePtr) -> bool {
        let a = airspace.borrow();
        a.is_active()
            && (self.config.is_class_enabled(a.get_class_or_type())
                || self.config.is_class_enabled(a.get_type_or_class()))
            && !self.get_ack_day(airspace)
    }

    pub fn update(
        &mut self,
        state: &AircraftState,
        glide_polar: &GlidePolar,
        task_stats: &TaskStats,
        circling: bool,
        dt: Duration,
    ) -> bool {
        let mut changed = false;

        // update warning states
        if self.airspaces.is_empty() {
            // no airspaces, no warnings possible
            assert!(self.warnings.is_empty());
            return false;
        }

        // save old state
        for w in self.warnings.iter_mut() {
            w.save_state();
        }

        // check from strongest to weakest alerts
        self.update_inside(state, glide_polar);
        self.update_glide(state, glide_polar);
        self.update_filter(state, circling);
        self.update_task(state, glide_polar, task_stats);

        // action changes
        let mut i = 0;
        while i < self.warnings.len() {
            if self.warnings[i].warning_live(self.config.acknowledgement_time, dt) {
                if self.warnings[i].changed_state() {
                    changed = true;
                }
                i += 1;
            } else {
                self.warnings.remove(i);
                changed = true;
            }
        }

        // sort by importance, most severe top (std::list::sort ist stabil)
        self.warnings.sort_by(|a, b| {
            if a.less(b) {
                std::cmp::Ordering::Less
            } else if b.less(a) {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });

        if changed {
            self.serial.increment();
        }
        changed
    }

    fn update_predicted(
        &mut self,
        state: &AircraftState,
        location_predicted: &GeoPoint,
        perf: &AirspaceAircraftPerformance,
        warning_state: WarningState,
        max_time: FloatDuration,
    ) -> bool {
        // time limit of intrusions, beyond which we are not interested
        let max_time_limit = std_min(self.config.warning_time as f64, max_time);

        // ceiling: nominally 1000m above the current altitude, at least altitude_warning_margin
        let m = if 1000u32 < self.config.altitude_warning_margin { self.config.altitude_warning_margin } else { 1000u32 };
        let ceiling = state.altitude + m as f64;

        let airspaces = self.airspaces;
        let mut visitor = AirspaceIntersectionWarningVisitor {
            base: IntersectionVisitorBase::default(),
            state: *state,
            perf,
            config: &self.config,
            warnings: &mut self.warnings,
            serial: &mut self.serial,
            warning_state,
            max_time: max_time_limit,
            found: false,
            max_alt: ceiling,
            mode_inside: false,
        };

        airspaces.visit_intersecting(&state.location, location_predicted, false, &mut visitor);

        visitor.mode_inside = true;
        for i in airspaces.query_inside(&state.location) {
            visitor.visit(i.get_airspace_ptr());
        }

        visitor.found
    }

    fn update_task(&mut self, state: &AircraftState, glide_polar: &GlidePolar, task_stats: &TaskStats) -> bool {
        if !glide_polar.is_valid() {
            return false;
        }

        let current_leg = &task_stats.current_leg;
        if !task_stats.task_valid || !current_leg.location_remaining.is_valid() {
            return false;
        }

        let solution = &current_leg.solution_remaining;
        if !solution.is_ok() || !solution.is_achievable() {
            return false;
        }

        let perf_task = AirspaceAircraftPerformance::from_polar_solution(glide_polar, &current_leg.solution_remaining);

        let mut location_tp = current_leg.location_remaining;
        let time_remaining = solution.time_elapsed;

        let vector = GeoVector::from_points(&state.location, &location_tp);
        let max_distance = self.config.warning_time as f64 * glide_polar.get_v_max();
        if vector.distance > max_distance {
            // truncate the task leg to the configured warning time
            location_tp = state.location.intermediate_point(&location_tp, max_distance);
        }

        self.update_predicted(state, &location_tp, &perf_task, WarningState::Task, time_remaining)
    }

    fn update_filter(&mut self, state: &AircraftState, circling: bool) -> bool {
        // update both filters even though we are using only one
        self.cruise_filter.update(state);
        self.circling_filter.update(state);

        let location_predicted = if circling {
            self.circling_filter.get_predicted_state(self.prediction_time_filter).location
        } else {
            self.cruise_filter.get_predicted_state(self.prediction_time_filter).location
        };

        let t = self.prediction_time_filter;
        if circling {
            let perf = AirspaceAircraftPerformance::from_filter(&self.circling_filter);
            self.update_predicted(state, &location_predicted, &perf, WarningState::Filter, t)
        } else {
            let perf = AirspaceAircraftPerformance::from_filter(&self.cruise_filter);
            self.update_predicted(state, &location_predicted, &perf, WarningState::Filter, t)
        }
    }

    fn update_glide(&mut self, state: &AircraftState, glide_polar: &GlidePolar) -> bool {
        if !glide_polar.is_valid() {
            return false;
        }

        let location_predicted = state.get_predicted_state(self.prediction_time_glide).location;
        let perf_glide = AirspaceAircraftPerformance::from_polar(glide_polar);
        let t = self.prediction_time_glide;
        self.update_predicted(state, &location_predicted, &perf_glide, WarningState::Glide, t)
    }

    fn update_inside(&mut self, state: &AircraftState, glide_polar: &GlidePolar) -> bool {
        if !glide_polar.is_valid() {
            return false;
        }

        let mut found = false;
        let airspaces = self.airspaces;
        for i in airspaces.query_inside(&state.location) {
            let airspace = i.get_airspace_ptr();
            let altitude = altitude_state(state);
            {
                let a = airspace.borrow();
                // ignore inactive airspaces
                if !a.is_active()
                    || !(self.config.is_class_enabled(a.get_class_or_type())
                        || self.config.is_class_enabled(a.get_type_or_class()))
                    || !a.inside_altitude(&altitude)
                {
                    continue;
                }
            }

            let idx = find_warning(&self.warnings, &airspace);
            if idx.is_none_or(|k| self.warnings[k].is_state_accepted(WarningState::Inside)) {
                let solution = {
                    let a = airspace.borrow();
                    let c = a.closest_point(&state.location, airspaces.get_projection());
                    let perf_glide = AirspaceAircraftPerformance::from_polar(glide_polar);
                    a.intercept_to(state, &c, airspaces.get_projection(), &perf_glide)
                };
                let k = match idx {
                    Some(k) => k,
                    None => {
                        self.serial.increment();
                        self.warnings.push(AirspaceWarning::new(airspace.clone()));
                        self.warnings.len() - 1
                    }
                };
                self.warnings[k].update_solution(WarningState::Inside, &solution);
                found = true;
            }
        }
        found
    }
}
