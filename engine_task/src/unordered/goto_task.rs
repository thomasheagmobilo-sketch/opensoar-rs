// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! `GotoTask` (Unordered/GotoTask.cpp).

use super::unordered_task::UnorderedTask;
use super::unordered_task_point::UnorderedTaskPoint;
use crate::abstract_task::AbstractTaskBase;
use crate::impl_unordered_abstract_task;
use crate::ordered::OrderedTaskPoint;
use crate::task_behaviour::TaskBehaviour;
use crate::task_type::TaskType;
use crate::waypoint::{WaypointPtr};
use crate::waypoint_source::WaypointSource;
use engine_glide::{AircraftState, GlidePolar};
use geo_core::GeoPoint;
use std::rc::Rc;

pub struct GotoTask {
    base: AbstractTaskBase,
    tp: Option<Rc<OrderedTaskPoint>>,
    waypoints: Rc<dyn WaypointSource>,
}

impl GotoTask {
    pub fn new(tb: &TaskBehaviour, wps: Rc<dyn WaypointSource>) -> Self {
        Self {
            base: AbstractTaskBase::new(TaskType::GOTO, tb),
            tp: None,
            waypoints: wps,
        }
    }

    /// `GotoTask::SetTaskBehaviour`.
    pub fn set_task_behaviour(&mut self, tb: &TaskBehaviour) {
        self.base.set_task_behaviour(tb);
        if let Some(tp) = &self.tp {
            tp.set_task_behaviour(tb);
        }
    }

    /// `GotoTask::DoGoto`.
    pub fn do_goto(&mut self, wp: WaypointPtr) -> bool {
        if self.base.task_behaviour.goto_nonlandable || wp.is_landable() {
            self.tp = Some(UnorderedTaskPoint::new(wp, &self.base.task_behaviour));
            self.base.stats.start.reset();
            self.base.force_full_update = true;
            true
        } else {
            false
        }
    }

    /// `GotoTask::TakeoffAutotask`.
    pub fn takeoff_autotask(&mut self, location: &GeoPoint, terrain_alt: f64) -> bool {
        if self.tp.is_some() {
            return false;
        }
        let wp = match self.waypoints.get_nearest_landable(location, 5000.0) {
            Some(w) => w,
            None => Rc::new(self.waypoints.generate_takeoff_point(location, terrain_alt)),
        };
        self.do_goto(wp)
    }

    pub fn task_size(&self) -> u32 {
        if self.tp.is_some() { 1 } else { 0 }
    }

    pub fn get_active_task_point(&self) -> Option<&Rc<OrderedTaskPoint>> {
        self.tp.as_ref()
    }

    pub fn set_active_task_point(&mut self, _index: u32) {}

    pub fn is_valid_task_point(&self, index_offset: i32) -> bool {
        index_offset == 0 && self.tp.is_some()
    }
}

impl UnorderedTask for GotoTask {
    fn ubase(&self) -> &AbstractTaskBase {
        &self.base
    }

    fn ubase_mut(&mut self) -> &mut AbstractTaskBase {
        &mut self.base
    }

    fn u_active(&self) -> Option<Rc<OrderedTaskPoint>> {
        self.tp.clone()
    }

    /// `GotoTask::UpdateSample`: nichts zu tun.
    fn u_update_sample(&mut self, _state: &AircraftState, _gp: &GlidePolar, _full: bool) -> bool {
        false
    }

    fn u_reset(&mut self) {
        // GotoTask hat kein eigenes Reset: AbstractTask::Reset
        self.base.reset();
    }
}

impl_unordered_abstract_task!(GotoTask);
