// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! `AbortTask` (Unordered/AbortTask.cpp). Die virtuellen `Clear`/`ClientUpdate`
//! der Unterklasse `AlternateTask` laufen ueber `AbortClient`.

use super::abort_intersection_test::AbortIntersectionTest;
use super::alternate_task::AlternatePoint;
use super::unordered_task::UnorderedTask;
use super::unordered_task_point::UnorderedTaskPoint;
use crate::abstract_task::AbstractTaskBase;
use crate::impl_unordered_abstract_task;
use crate::ordered::OrderedTaskPoint;
use crate::task_behaviour::TaskBehaviour;
use crate::task_type::TaskType;
use crate::waypoint::WaypointPtr;
use crate::waypoint_source::WaypointSource;
use engine_glide::task_solution::glide_solution_remaining_point;
use engine_glide::{AircraftState, GlidePolar, GlideResult};
use geo_core::{AGeoPoint, GeoVector};
use rtree_rs::libcxx_algo;
use std::rc::Rc;

const MAX_ABORT: usize = 10;
const MIN_SEARCH_RANGE: f64 = 50000.0;
const MAX_SEARCH_RANGE: f64 = 100000.0;

/// `AbortTask::AlternateTaskPoint`.
pub struct AlternateTaskPoint {
    pub point: Rc<OrderedTaskPoint>,
    pub solution: GlideResult,
}

/// Virtuelle Haken der Unterklasse (`Clear`, `ClientUpdate`).
pub trait AbortClient {
    fn clear(&mut self);
    fn client_update(&mut self, state_now: &AircraftState, reachable: bool, points: &[AlternateTaskPoint]);
}

/// Der Haken von `AbortTask` selbst (`ClientUpdate` ist leer).
pub struct NoClient;

impl AbortClient for NoClient {
    fn clear(&mut self) {}
    fn client_update(&mut self, _s: &AircraftState, _r: bool, _p: &[AlternateTaskPoint]) {}
}

pub struct AbortTask {
    pub(crate) base: AbstractTaskBase,
    pub(crate) task_points: Vec<AlternateTaskPoint>,
    is_active: bool,
    waypoints: Rc<dyn WaypointSource>,
    intersection_test: Option<Rc<dyn AbortIntersectionTest>>,
    active_waypoint: u32,
    reachable_landable: bool,
}

fn is_reachable(result: &GlideResult, final_glide: bool) -> bool {
    if final_glide {
        result.is_final_glide()
    } else {
        result.is_achievable()
    }
}

impl AbortTask {
    pub fn new(tb: &TaskBehaviour, wps: Rc<dyn WaypointSource>) -> Self {
        Self {
            base: AbstractTaskBase::new(TaskType::ABORT, tb),
            task_points: Vec::new(),
            is_active: false,
            waypoints: wps,
            intersection_test: None,
            active_waypoint: 0,
            reachable_landable: false,
        }
    }

    /// `AbortTask::SetTaskBehaviour`.
    pub fn set_task_behaviour(&mut self, tb: &TaskBehaviour) {
        self.base.set_task_behaviour(tb);
        for tp in &self.task_points {
            tp.point.set_task_behaviour(tb);
        }
    }

    pub fn get_alternate(&self, i: usize) -> &Rc<OrderedTaskPoint> {
        &self.task_points[i].point
    }

    pub fn get_alternate_solution(&self, i: usize) -> &GlideResult {
        &self.task_points[i].solution
    }

    pub fn get_active_index(&self) -> u32 {
        self.base.active_task_point
    }
    pub fn has_reachable_landable(&self) -> bool {
        self.reachable_landable
    }

    pub fn set_active(&mut self, active: bool) {
        self.is_active = active;
    }

    pub fn set_intersection_test(&mut self, test: Option<Rc<dyn AbortIntersectionTest>>) {
        self.intersection_test = test;
    }

    pub fn task_size(&self) -> u32 {
        self.task_points.len() as u32
    }

    /// `AbortTask::GetActiveTaskPoint`.
    pub fn get_active_task_point(&self) -> Option<&Rc<OrderedTaskPoint>> {
        self.task_points
            .get(self.base.active_task_point as usize)
            .map(|t| &t.point)
    }

    /// `AbortTask::SetActiveTaskPoint`.
    pub fn set_active_task_point(&mut self, index: u32) {
        if index == self.base.active_task_point {
            return;
        }
        if (index as usize) < self.task_points.len() {
            self.base.active_task_point = index;
            self.active_waypoint = self.task_points[index as usize].point.get_waypoint_ptr().id.get();
            self.base.stats.start.reset();
            self.base.force_full_update = true;
        }
    }

    /// `AbortTask::IsValidTaskPoint`.
    pub fn is_valid_task_point(&self, index_offset: i32) -> bool {
        let index = self.base.active_task_point.wrapping_add(index_offset as u32);
        (index as usize) < self.task_points.len()
    }

    /// `AbortTask::GetHome`.
    pub fn get_home(&self) -> Option<WaypointPtr> {
        self.waypoints.get_home()
    }

    /// `AbortTask::GetHomeVector`.
    pub fn get_home_vector(&self, state: &AircraftState) -> GeoVector {
        match self.get_home() {
            Some(home) => state.location.distance_bearing(&home.location),
            None => GeoVector::invalid(),
        }
    }

    /// `AbortTask::Clear`.
    fn clear_base(&mut self) {
        self.task_points.clear();
        self.reachable_landable = false;
    }

    fn is_task_full(&self) -> bool {
        self.task_points.len() >= MAX_ABORT
    }

    /// `AbortTask::GetAbortRange` (`std::clamp`).
    #[allow(clippy::manual_clamp)] // bitgleich zu C++: NaN/-0.0 wie std::min/max
    fn get_abort_range(&self, state: &AircraftState, glide_polar: &GlidePolar) -> f64 {
        let v = state.altitude * glide_polar.get_best_ld();
        if v < MIN_SEARCH_RANGE {
            MIN_SEARCH_RANGE
        } else if MAX_SEARCH_RANGE < v {
            MAX_SEARCH_RANGE
        } else {
            v
        }
    }

    /// `AbortTask::FillReachable`.
    fn fill_reachable(
        &mut self,
        state: &AircraftState,
        approx_waypoints: &mut Vec<AlternatePoint>,
        polar: &GlidePolar,
        only_airfield: bool,
        final_glide: bool,
    ) -> bool {
        if self.is_task_full() || approx_waypoints.is_empty() {
            return false;
        }

        let mut found_final_glide = false;
        let mut q: Vec<AlternatePoint> = Vec::with_capacity(32);

        let mut vi = 0usize;
        while vi < approx_waypoints.len() {
            let waypoint = approx_waypoints[vi].waypoint.clone();
            if only_airfield && !waypoint.is_airport() {
                vi += 1;
                continue;
            }

            let t = UnorderedTaskPoint::new(waypoint.clone(), &self.base.task_behaviour);
            let result = glide_solution_remaining_point(
                &*t,
                state,
                &self.base.task_behaviour.glide,
                polar,
                0.0,
            );

            if is_reachable(&result, final_glide) {
                let mut intersects = false;
                let is_reachable_final = is_reachable(&result, true);
                if let Some(test) = &self.intersection_test
                    && final_glide && is_reachable_final {
                        intersects = test.intersects(&AGeoPoint::new(
                            waypoint.location,
                            result.min_arrival_altitude,
                        ));
                    }

                if !intersects {
                    q.push(AlternatePoint {
                        waypoint,
                        solution: result,
                    });
                    approx_waypoints.remove(vi);
                    if is_reachable_final {
                        found_final_glide = true;
                    }
                    continue;
                }
            }

            vi += 1;
        }

        libcxx_algo::sort(&mut q, |x, y| {
            x.solution.time_elapsed + x.solution.time_virtual
                < y.solution.time_elapsed + y.solution.time_virtual
        });

        let n = std::cmp::min(q.len(), MAX_ABORT - self.task_points.len());
        for top in q.iter().take(n) {
            let point = UnorderedTaskPoint::new(top.waypoint.clone(), &self.base.task_behaviour);
            self.task_points.push(AlternateTaskPoint {
                point,
                solution: top.solution.clone(),
            });
            let i = self.task_points.len() - 1;
            if self.task_points[i].point.get_waypoint_ptr().id.get() == self.active_waypoint {
                self.base.active_task_point = i as u32;
            }
        }

        found_final_glide
    }

    /// `AbortTask::UpdateSample` mit den virtuellen Haken der Unterklasse.
    pub fn update_sample_with(
        &mut self,
        state: &AircraftState,
        glide_polar: &GlidePolar,
        client: &mut dyn AbortClient,
    ) -> bool {

        self.clear_with(client);

        let active_waypoint_on_entry: u32;
        if self.is_active {
            active_waypoint_on_entry = self.active_waypoint;
        } else {
            self.active_waypoint = 0;
            active_waypoint_on_entry = u32::MAX;
        }

        self.base.active_task_point = 0;

        if !glide_polar.is_valid() {
            return false;
        }

        let mut approx_waypoints: Vec<AlternatePoint> = Vec::with_capacity(128);
        let range = self.get_abort_range(state, glide_polar);
        self.waypoints
            .visit_within_range(&state.location, range, &mut |wp| {
                if wp.is_landable() {
                    approx_waypoints.push(AlternatePoint::new(wp.clone()));
                }
            });

        if approx_waypoints.is_empty() {
            return false;
        }

        let r1 = self.fill_reachable(state, &mut approx_waypoints, glide_polar, true, true);
        self.reachable_landable |= r1;
        let r2 = self.fill_reachable(state, &mut approx_waypoints, glide_polar, false, true);
        self.reachable_landable |= r2;

        client.client_update(state, true, &self.task_points);

        self.fill_reachable(state, &mut approx_waypoints, glide_polar, false, false);

        client.client_update(state, false, &self.task_points);

        if !self.task_points.is_empty() {
            let task_point = &self.task_points[self.base.active_task_point as usize].point;
            self.active_waypoint = task_point.get_waypoint_ptr().id.get();

            if self.is_active && active_waypoint_on_entry != self.active_waypoint {
                self.base.stats.start.reset();
                self.base.force_full_update = true;
                return true;
            }
        }

        false
    }

    fn clear_with(&mut self, client: &mut dyn AbortClient) {
        self.clear_base();
        client.clear();
    }

    /// `AbortTask::Reset`.
    pub fn reset_with(&mut self, client: &mut dyn AbortClient) {
        self.clear_with(client);
        self.base.reset();
    }
}

impl UnorderedTask for AbortTask {
    fn ubase(&self) -> &AbstractTaskBase {
        &self.base
    }

    fn ubase_mut(&mut self) -> &mut AbstractTaskBase {
        &mut self.base
    }

    fn u_active(&self) -> Option<Rc<OrderedTaskPoint>> {
        self.get_active_task_point().cloned()
    }

    fn u_update_sample(&mut self, state: &AircraftState, gp: &GlidePolar, _full: bool) -> bool {
        self.update_sample_with(state, gp, &mut NoClient)
    }

    fn u_reset(&mut self) {
        self.reset_with(&mut NoClient);
    }
}

impl_unordered_abstract_task!(AbortTask);
