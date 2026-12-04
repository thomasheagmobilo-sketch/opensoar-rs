// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use std::any::Any;

use super::observation_zone_point::{base_equals, random_point_in_sector};
use super::{Boundary, ObservationZone, ObservationZonePoint, Shape, SymmetricSectorZone};
use geo_core::GeoPoint;
use math_core::Angle;

pub struct LineSectorZone {
    pub(crate) symmetric: SymmetricSectorZone,
}

impl LineSectorZone {
    pub fn new(loc: GeoPoint, length: f64) -> Self {
        let mut result = Self {
            symmetric: SymmetricSectorZone::new_with_shape(
                Shape::LINE,
                false,
                false,
                loc,
                length / 2.0,
                Angle::half_circle(),
            ),
        };
        result.update_sector();
        result
    }

    pub fn new_default(loc: GeoPoint) -> Self {
        Self::new(loc, 1000.0)
    }

    pub fn set_length(&mut self, new_length: f64) {
        self.symmetric.set_radius(new_length / 2.0);
    }

    pub fn get_length(&self) -> f64 {
        2.0 * self.symmetric.get_radius()
    }

    pub fn distance_to(&self, reference: GeoPoint) -> f64 {
        self.symmetric.distance_to(reference)
    }

    pub fn update_sector(&mut self) {
        self.symmetric.update_sector();
    }

    pub(crate) fn clone_fields_with_reference(&self, reference: GeoPoint) -> Self {
        Self {
            symmetric: self.symmetric.clone_fields_with_reference(reference),
        }
    }
}

impl ObservationZone for LineSectorZone {
    fn shape(&self) -> Shape {
        self.symmetric.shape()
    }

    fn is_in_sector(&self, location: GeoPoint) -> bool {
        self.symmetric.is_in_sector(location)
    }

    fn can_start_through_top(&self) -> bool {
        self.symmetric.can_start_through_top()
    }

    fn transition_constraint(&self, location: GeoPoint, last_location: GeoPoint) -> bool {
        let radius = self.symmetric.sector.base.radius;
        self.distance_to(location) <= radius && self.distance_to(last_location) <= radius
    }

    fn get_boundary(&self) -> Boundary {
        self.symmetric.get_boundary()
    }

    fn score_adjustment(&self) -> f64 {
        0.0
    }
}

impl ObservationZonePoint for LineSectorZone {
    fn set_legs(&mut self, previous: Option<GeoPoint>, next: Option<GeoPoint>) {
        self.symmetric.set_legs(previous, next);
    }

    fn equals(&self, other: &dyn ObservationZonePoint) -> bool {
        // OpenSoar erbt SymmetricSectorZone::Equals (SymmetricSectorZone.cpp:38-43):
        // Radius und Sektorwinkel werden verglichen
        base_equals(self, other)
            && other
                .as_any()
                .downcast_ref::<LineSectorZone>()
                .is_some_and(|z| {
                    self.symmetric.sector.base.get_radius()
                        == z.symmetric.sector.base.get_radius()
                        && self.symmetric.get_sector_angle() == z.symmetric.get_sector_angle()
                })
    }

    fn get_random_point_in_sector(&self, mag: f64) -> GeoPoint {
        random_point_in_sector(self, self.symmetric.sector.base.radius, mag)
    }

    fn clone_with_reference(&self, reference: GeoPoint) -> Box<dyn ObservationZonePoint> {
        Box::new(self.clone_fields_with_reference(reference))
    }

    fn get_reference(&self) -> GeoPoint {
        self.symmetric.get_reference()
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
