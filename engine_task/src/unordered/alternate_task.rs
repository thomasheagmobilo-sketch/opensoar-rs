// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! `AlternateTask` (Unordered/AlternateTask.cpp), `AlternatePoint`, `AlternateList`.

use super::abort_task::{AbortClient, AbortTask, AlternateTaskPoint};
use super::unordered_task::UnorderedTask;
use crate::abstract_task::AbstractTaskBase;
use crate::ordered::OrderedTaskPoint;
use crate::task_behaviour::TaskBehaviour;
use crate::waypoint::WaypointPtr;
use crate::waypoint_source::WaypointSource;
use engine_glide::{AircraftState, GlidePolar, GlideResult};
use geo_core::{double_distance, GeoPoint};
use rtree_rs::libcxx_algo;
use std::rc::Rc;

/// `AlternatePoint`.
#[derive(Clone)]
pub struct AlternatePoint {
    pub waypoint: WaypointPtr,
    pub solution: GlideResult,
}

impl AlternatePoint {
    /// `AlternatePoint(const WaypointPtr &)`: Loesung zurueckgesetzt.
    pub fn new(waypoint: WaypointPtr) -> Self {
        let mut solution = GlideResult::blank();
        solution.reset();
        Self { waypoint, solution }
    }

    pub fn with_solution(waypoint: WaypointPtr, solution: GlideResult) -> Self {
        Self { waypoint, solution }
    }
}

/// `AlternateList` (std::vector<AlternatePoint>).
pub type AlternateList = Vec<AlternatePoint>;

const MAX_ALTERNATES: usize = 6;

#[derive(Clone)]
struct Divert {
    point: AlternatePoint,
    delta: f64,
}

struct AlternateClient {
    alternates: AlternateList,
    destination: GeoPoint,
}

impl AlternateClient {
    fn is_waypoint_in_alternates(&self, waypoint: &WaypointPtr) -> bool {
        self.alternates.iter().any(|i| i.waypoint.id == waypoint.id)
    }
}

impl AbortClient for AlternateClient {
    /// `AlternateTask::Clear` (ohne den AbortTask-Anteil).
    fn clear(&mut self) {
        self.alternates.clear();
    }

    /// `AlternateTask::ClientUpdate`.
    fn client_update(&mut self, state_now: &AircraftState, _reachable: bool, points: &[AlternateTaskPoint]) {
        if !self.destination.is_valid() {
            return;
        }

        let mut q: Vec<Divert> = Vec::with_capacity(points.len());

        let straight_distance = state_now.location.distance(&self.destination);

        for i in points {
            let wp = i.point.get_waypoint_ptr();
            let diversion_distance =
                double_distance(&state_now.location, &wp.location, &self.destination);
            let delta = straight_distance - diversion_distance;
            q.push(Divert {
                point: AlternatePoint::with_solution(wp, i.solution.clone()),
                delta,
            });
        }

        libcxx_algo::sort(&mut q, |x, y| x.delta > y.delta);

        let n = std::cmp::min(q.len(), MAX_ALTERNATES);
        for top in q.iter().take(n) {
            if !self.is_waypoint_in_alternates(&top.point.waypoint) {
                self.alternates.push(top.point.clone());
            }
        }
    }
}

pub struct AlternateTask {
    abort: AbortTask,
    client: AlternateClient,
}

impl AlternateTask {
    pub fn new(tb: &TaskBehaviour, wps: Rc<dyn WaypointSource>) -> Self {
        Self {
            abort: AbortTask::new(tb, wps),
            client: AlternateClient {
                alternates: Vec::with_capacity(64),
                destination: GeoPoint::invalid(),
            },
        }
    }

    pub fn abort(&self) -> &AbortTask {
        &self.abort
    }

    pub fn abort_mut(&mut self) -> &mut AbortTask {
        &mut self.abort
    }

    /// `AlternateTask::SetTaskDestination`.
    pub fn set_task_destination(&mut self, destination: &GeoPoint) {
        self.client.destination = *destination;
    }

    pub fn get_alternates(&self) -> &AlternateList {
        &self.client.alternates
    }

    pub fn set_task_behaviour(&mut self, tb: &TaskBehaviour) {
        self.abort.set_task_behaviour(tb);
    }

    /// `AlternateTask::Reset`.
    fn reset_alternate(&mut self) {
        self.abort.reset_with(&mut self.client);
        self.client.destination = GeoPoint::invalid();
    }
}

impl UnorderedTask for AlternateTask {
    fn ubase(&self) -> &AbstractTaskBase {
        &self.abort.base
    }

    fn ubase_mut(&mut self) -> &mut AbstractTaskBase {
        &mut self.abort.base
    }

    fn u_active(&self) -> Option<Rc<OrderedTaskPoint>> {
        self.abort.get_active_task_point().cloned()
    }

    fn u_update_sample(&mut self, state: &AircraftState, gp: &GlidePolar, _full: bool) -> bool {
        self.abort.update_sample_with(state, gp, &mut self.client)
    }

    fn u_reset(&mut self) {
        self.reset_alternate();
    }
}

crate::impl_unordered_abstract_task!(AlternateTask);
