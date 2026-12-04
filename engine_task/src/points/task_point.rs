// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use engine_glide::glide_solvers::TaskPointLike;
use geo_core::{GeoPoint, GeoVector};

use super::TaskPointType;

pub trait TaskPointExt {
    fn get_type(&self) -> TaskPointType;
    fn get_location(&self) -> GeoPoint;

    fn get_location_remaining(&self) -> GeoPoint;

    fn get_vector_remaining(&self, reference: &GeoPoint) -> GeoVector;

    fn get_next_leg_vector(&self) -> GeoVector;

    fn get_elevation(&self) -> f64 {
        0.0
    }

    fn has_target(&self) -> bool {
        self.get_type() == TaskPointType::AAT
    }

    fn distance(&self, reference: &GeoPoint) -> f64 {
        self.get_location().distance(reference)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct TaskPoint {
    pub task_point_type: TaskPointType,
    pub location: GeoPoint,
}

impl TaskPoint {
    pub const fn new(task_point_type: TaskPointType, location: GeoPoint) -> Self {
        Self {
            task_point_type,
            location,
        }
    }

    pub const fn get_type(&self) -> TaskPointType {
        self.task_point_type
    }

    pub fn is_intermediate_point(&self) -> bool {
        self.task_point_type == TaskPointType::AST
            || self.task_point_type == TaskPointType::AAT
    }

    pub const fn get_location(&self) -> GeoPoint {
        self.location
    }

    pub const fn get_location_remaining(&self) -> GeoPoint {
        self.location
    }

    pub fn get_vector_remaining(&self, reference: &GeoPoint) -> GeoVector {
        reference.distance_bearing(&self.location)
    }

    pub fn get_next_leg_vector(&self) -> GeoVector {
        GeoVector::invalid()
    }

    pub fn has_target(&self) -> bool {
        self.task_point_type == TaskPointType::AAT
    }

    pub fn distance(&self, reference: &GeoPoint) -> f64 {
        self.location.distance(reference)
    }
}

impl TaskPointExt for TaskPoint {
    fn get_type(&self) -> TaskPointType {
        self.task_point_type
    }

    fn get_location(&self) -> GeoPoint {
        self.location
    }

    fn get_location_remaining(&self) -> GeoPoint {
        self.location
    }

    fn get_vector_remaining(&self, reference: &GeoPoint) -> GeoVector {
        TaskPoint::get_vector_remaining(self, reference)
    }

    fn get_next_leg_vector(&self) -> GeoVector {
        TaskPoint::get_next_leg_vector(self)
    }
}

impl TaskPointLike for TaskPoint {
    fn vector_remaining(&self, location: GeoPoint) -> GeoVector {
        self.get_vector_remaining(&location)
    }

    fn elevation(&self) -> f64 {
        0.0
    }
}
