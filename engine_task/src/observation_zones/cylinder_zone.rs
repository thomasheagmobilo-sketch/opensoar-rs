// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use std::any::Any;

use super::observation_zone_point::{base_equals, random_point_in_sector};
use super::{Boundary, ObservationZone, ObservationZonePoint, Shape};
use geo_core::{GeoPoint, GeoVector};
use math_core::Angle;

pub struct CylinderZone {
    pub(crate) shape: Shape,
    pub(crate) can_start_through_top: bool,
    pub(crate) reference: GeoPoint,
    pub(crate) radius: f64,
}

impl CylinderZone {
    pub const MAT_RADIUS: f64 = 1609.344;

    pub fn new(loc: GeoPoint, radius: f64) -> Self {
        Self::new_with_shape(Shape::CYLINDER, true, loc, radius)
    }

    pub fn new_with_shape(
        shape: Shape,
        can_start_through_top: bool,
        loc: GeoPoint,
        radius: f64,
    ) -> Self {
        Self {
            shape,
            can_start_through_top,
            reference: loc,
            radius,
        }
    }

    pub fn create_mat_cylinder_zone(loc: GeoPoint) -> Box<Self> {
        Box::new(Self::new_with_shape(
            Shape::MAT_CYLINDER,
            true,
            loc,
            Self::MAT_RADIUS,
        ))
    }

    pub fn set_radius(&mut self, new_radius: f64) {
        self.radius = new_radius;
    }

    pub fn get_radius(&self) -> f64 {
        self.radius
    }

    pub fn get_reference(&self) -> GeoPoint {
        self.reference
    }

    pub fn distance_to(&self, reference: GeoPoint) -> f64 {
        self.reference.distance(&reference)
    }

    pub(crate) fn clone_fields_with_reference(&self, reference: GeoPoint) -> Self {
        Self {
            shape: self.shape,
            can_start_through_top: self.can_start_through_top,
            reference,
            radius: self.radius,
        }
    }
}

impl ObservationZone for CylinderZone {
    fn shape(&self) -> Shape {
        self.shape
    }

    fn is_in_sector(&self, location: GeoPoint) -> bool {
        self.reference.distance(&location) <= self.radius
    }

    fn can_start_through_top(&self) -> bool {
        self.can_start_through_top
    }

    fn transition_constraint(&self, _location: GeoPoint, _last_location: GeoPoint) -> bool {
        true
    }

    fn get_boundary(&self) -> Boundary {
        let mut boundary = Boundary::new();
        let steps: u32 = 20;
        let delta = Angle::full_circle() / steps as f64;
        let mut vector = GeoVector::new(self.radius, Angle::zero());
        for _ in 0..steps {
            boundary.push_front(vector.end_point(&self.reference));
            vector.bearing += delta;
        }
        boundary
    }

    fn score_adjustment(&self) -> f64 {
        self.radius
    }
}

impl ObservationZonePoint for CylinderZone {
    fn set_legs(&mut self, _previous: Option<GeoPoint>, _next: Option<GeoPoint>) {}

    fn equals(&self, other: &dyn ObservationZonePoint) -> bool {
        base_equals(self, other)
            && other
                .as_any()
                .downcast_ref::<CylinderZone>()
                .is_some_and(|z| self.radius == z.radius)
    }

    fn get_random_point_in_sector(&self, mag: f64) -> GeoPoint {
        random_point_in_sector(self, self.radius, mag)
    }

    fn clone_with_reference(&self, reference: GeoPoint) -> Box<dyn ObservationZonePoint> {
        Box::new(self.clone_fields_with_reference(reference))
    }

    fn get_reference(&self) -> GeoPoint {
        self.reference
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
