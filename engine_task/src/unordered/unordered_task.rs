// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! `UnorderedTask` (Unordered/UnorderedTask.cpp). Die gemeinsamen Methoden der
//! C++-Zwischenklasse werden per Makro in die `AbstractTask`-Umsetzung von
//! Goto-/Abbruchaufgabe eingesetzt.

use crate::abstract_task::AbstractTaskBase;
use crate::ordered::OrderedTaskPoint;
use std::rc::Rc;

/// Was die abgeleiteten Klassen (GotoTask, AbortTask) beisteuern.
pub trait UnorderedTask {
    fn ubase(&self) -> &AbstractTaskBase;
    fn ubase_mut(&mut self) -> &mut AbstractTaskBase;
    /// `GetActiveTaskPoint()`.
    fn u_active(&self) -> Option<Rc<OrderedTaskPoint>>;
    /// `UpdateSample()` der abgeleiteten Klasse.
    fn u_update_sample(
        &mut self,
        state: &engine_glide::AircraftState,
        glide_polar: &engine_glide::GlidePolar,
        full_update: bool,
    ) -> bool;
    /// `Reset()` der abgeleiteten Klasse.
    fn u_reset(&mut self);
}

#[macro_export]
macro_rules! impl_unordered_abstract_task {
    ($t:ty) => {
        impl $crate::abstract_task::AbstractTask for $t {
            fn base(&self) -> &$crate::abstract_task::AbstractTaskBase {
                $crate::unordered::UnorderedTask::ubase(self)
            }

            fn base_mut(&mut self) -> &mut $crate::abstract_task::AbstractTaskBase {
                $crate::unordered::UnorderedTask::ubase_mut(self)
            }

            fn check_task(&self) -> $crate::ordered::validation_error::TaskValidationErrorSet {
                let mut errors = $crate::ordered::validation_error::TaskValidationErrorSet::new();
                if $crate::unordered::UnorderedTask::u_active(self).is_none() {
                    errors.set(
                        $crate::ordered::validation_error::TaskValidationErrorType::EMPTY_TASK,
                    );
                }
                errors
            }

            fn active_point_info(
                &self,
                location: &geo_core::GeoPoint,
            ) -> Option<(geo_core::GeoPoint, geo_core::GeoVector, geo_core::GeoVector, f64)> {
                $crate::unordered::UnorderedTask::u_active(self).map(|tp| {
                    (
                        tp.get_location_remaining(),
                        tp.get_vector_remaining(location),
                        tp.get_next_leg_vector(),
                        tp.elevation(),
                    )
                })
            }

            fn update_sample(
                &mut self,
                state_now: &engine_glide::AircraftState,
                glide_polar: &engine_glide::GlidePolar,
                full_update: bool,
            ) -> bool {
                $crate::unordered::UnorderedTask::u_update_sample(
                    self,
                    state_now,
                    glide_polar,
                    full_update,
                )
            }

            /// `UnorderedTask::CheckTransitions`.
            fn check_transitions(
                &mut self,
                state_now: &engine_glide::AircraftState,
                _state_last: &engine_glide::AircraftState,
            ) -> bool {
                let base = $crate::unordered::UnorderedTask::ubase_mut(self);
                if !base.stats.task_valid || !state_now.flying {
                    return false;
                }
                if !base.stats.start.has_started() {
                    base.stats.start.set_started(state_now);
                    return true;
                }
                false
            }

            /// `UnorderedTask::CalcBestMC`.
            fn calc_best_mc(
                &self,
                state_now: &engine_glide::AircraftState,
                glide_polar: &engine_glide::GlidePolar,
                best: &mut f64,
            ) -> bool {
                match $crate::unordered::UnorderedTask::u_active(self) {
                    Some(tp) if state_now.location.is_valid() => {
                        let mut bmc = $crate::solvers::TaskBestMc::new_single(
                            &tp,
                            state_now,
                            &$crate::unordered::UnorderedTask::ubase(self).task_behaviour.glide,
                            glide_polar,
                        );
                        bmc.search_result(glide_polar.get_mc(), best)
                    }
                    _ => {
                        *best = glide_polar.get_mc();
                        false
                    }
                }
            }

            /// `UnorderedTask::CalcRequiredGlide`.
            fn calc_required_glide(
                &self,
                state_now: &engine_glide::AircraftState,
                glide_polar: &engine_glide::GlidePolar,
            ) -> f64 {
                match $crate::unordered::UnorderedTask::u_active(self) {
                    Some(tp) if state_now.location.is_valid() => {
                        let mut bgr = $crate::solvers::TaskGlideRequired::new_single(
                            &tp,
                            state_now,
                            &$crate::unordered::UnorderedTask::ubase(self).task_behaviour.glide,
                            glide_polar,
                        );
                        bgr.search(0.0)
                    }
                    _ => 0.0,
                }
            }

            /// `UnorderedTask::CalcGradient`.
            fn calc_gradient(&self, state_now: &engine_glide::AircraftState) -> f64 {
                self.calc_leg_gradient(state_now)
            }

            fn scan_total_start_time(&mut self) -> basis_core::TimeStamp {
                basis_core::TimeStamp::undefined()
            }

            fn scan_leg_start_time(&mut self) -> basis_core::TimeStamp {
                basis_core::TimeStamp::undefined()
            }

            /// `UnorderedTask::ScanDistanceNominal`.
            fn scan_distance_nominal(&self) -> f64 {
                let total = &$crate::unordered::UnorderedTask::ubase(self).stats.total;
                if total.remaining.is_defined() {
                    total.remaining.get_distance()
                } else {
                    0.0
                }
            }

            fn scan_distance_planned(&mut self) -> f64 {
                self.scan_distance_nominal()
            }

            /// `UnorderedTask::ScanDistanceRemaining`.
            fn scan_distance_remaining(&mut self, location: &geo_core::GeoPoint) -> f64 {
                match $crate::unordered::UnorderedTask::u_active(self) {
                    Some(tp) if location.is_valid() => tp.get_location().distance(location),
                    _ => 0.0,
                }
            }

            fn scan_distance_scored(&mut self, _location: &geo_core::GeoPoint) -> f64 {
                0.0
            }

            fn scan_distance_travelled(&mut self, _location: &geo_core::GeoPoint) -> f64 {
                0.0
            }

            fn scan_distance_min_max(
                &mut self,
                _location: &geo_core::GeoPoint,
                _full: bool,
                dmin: &mut f64,
                dmax: &mut f64,
            ) {
                let d = self.scan_distance_nominal();
                *dmax = d;
                *dmin = d;
            }

            fn scan_distance_max_total(&mut self) -> f64 {
                self.scan_distance_nominal()
            }

            /// `UnorderedTask::GlideSolutionRemaining`.
            fn glide_solution_remaining(
                &mut self,
                state: &engine_glide::AircraftState,
                polar: &engine_glide::GlidePolar,
                total: &mut engine_glide::GlideResult,
                leg: &mut engine_glide::GlideResult,
            ) {
                let mut res = engine_glide::GlideResult::blank();
                match $crate::unordered::UnorderedTask::u_active(self) {
                    Some(tp) if state.location.is_valid() => {
                        res = engine_glide::task_solution::glide_solution_remaining_point(
                            &*tp,
                            state,
                            &$crate::unordered::UnorderedTask::ubase(self).task_behaviour.glide,
                            polar,
                            0.0,
                        );
                        res.calc_deferred();
                    }
                    _ => res.reset(),
                }
                *total = res.clone();
                *leg = res;
            }

            fn glide_solution_travelled(
                &mut self,
                _state: &engine_glide::AircraftState,
                _glide_polar: &engine_glide::GlidePolar,
                total: &mut engine_glide::GlideResult,
                leg: &mut engine_glide::GlideResult,
            ) {
                let mut null_res = engine_glide::GlideResult::blank();
                null_res.reset();
                *total = null_res.clone();
                *leg = null_res;
            }

            /// `UnorderedTask::GlideSolutionPlanned`.
            fn glide_solution_planned(
                &mut self,
                _state: &engine_glide::AircraftState,
                _glide_polar: &engine_glide::GlidePolar,
                total: &mut engine_glide::GlideResult,
                leg: &mut engine_glide::GlideResult,
                total_remaining_effective: &mut $crate::stats::DistanceStat,
                leg_remaining_effective: &mut $crate::stats::DistanceStat,
                solution_remaining_total: &engine_glide::GlideResult,
                solution_remaining_leg: &engine_glide::GlideResult,
            ) {
                *total = solution_remaining_total.clone();
                *leg = solution_remaining_leg.clone();
                if total.is_ok() {
                    total_remaining_effective.set_distance(total.vector.distance);
                } else {
                    total_remaining_effective.reset();
                }
                if leg.is_ok() {
                    leg_remaining_effective.set_distance(leg.vector.distance);
                } else {
                    leg_remaining_effective.reset();
                }
            }

            fn is_scored(&self) -> bool {
                false
            }

            fn reset(&mut self) {
                $crate::unordered::UnorderedTask::u_reset(self)
            }
        }
    };
}
