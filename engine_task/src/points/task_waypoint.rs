// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use engine_glide::glide_solvers::TaskPointLike;
use geo_core::{GeoPoint, GeoVector};

use crate::waypoint::{Waypoint, WaypointPtr};

use super::{TaskPoint, TaskPointExt, TaskPointType};

#[derive(Clone, Debug)]
pub struct TaskWaypoint {
    pub(crate) task_point: TaskPoint,
    pub(crate) waypoint: WaypointPtr,
}

impl TaskWaypoint {
    pub fn new(task_point_type: TaskPointType, waypoint: WaypointPtr) -> Self {
        Self {
            task_point: TaskPoint::new(task_point_type, waypoint.location),
            waypoint,
        }
    }

    pub fn get_waypoint(&self) -> &Waypoint {
        &self.waypoint
    }

    pub fn get_waypoint_ptr(&self) -> WaypointPtr {
        self.waypoint.clone()
    }

    pub fn get_base_elevation(&self) -> f64 {
        self.waypoint.get_elevation_or_zero()
    }

    pub fn get_type(&self) -> TaskPointType {
        self.task_point.get_type()
    }

    pub fn is_intermediate_point(&self) -> bool {
        self.task_point.is_intermediate_point()
    }

    pub fn get_location(&self) -> GeoPoint {
        self.task_point.get_location()
    }

    pub fn get_location_remaining(&self) -> GeoPoint {
        self.task_point.get_location_remaining()
    }

    pub fn get_vector_remaining(&self, reference: &GeoPoint) -> GeoVector {
        self.task_point.get_vector_remaining(reference)
    }

    pub fn get_next_leg_vector(&self) -> GeoVector {
        self.task_point.get_next_leg_vector()
    }

    pub fn has_target(&self) -> bool {
        self.task_point.has_target()
    }

    pub fn get_elevation(&self) -> f64 {
        self.get_base_elevation()
    }
}

impl TaskPointExt for TaskWaypoint {
    fn get_type(&self) -> TaskPointType {
        TaskWaypoint::get_type(self)
    }

    fn get_location(&self) -> GeoPoint {
        TaskWaypoint::get_location(self)
    }

    fn get_location_remaining(&self) -> GeoPoint {
        TaskWaypoint::get_location_remaining(self)
    }

    fn get_vector_remaining(&self, reference: &GeoPoint) -> GeoVector {
        TaskWaypoint::get_vector_remaining(self, reference)
    }

    fn get_next_leg_vector(&self) -> GeoVector {
        TaskWaypoint::get_next_leg_vector(self)
    }

    fn get_elevation(&self) -> f64 {
        TaskWaypoint::get_elevation(self)
    }
}

impl TaskPointLike for TaskWaypoint {
    fn vector_remaining(&self, location: GeoPoint) -> GeoVector {
        TaskWaypoint::get_vector_remaining(self, &location)
    }

    fn elevation(&self) -> f64 {
        TaskWaypoint::get_elevation(self)
    }
}
