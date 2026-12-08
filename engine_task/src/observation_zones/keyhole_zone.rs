// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use std::any::Any;

use super::observation_zone_point::{base_equals, random_point_in_sector};
use super::{Boundary, ObservationZone, ObservationZonePoint, Shape, SymmetricSectorZone};
use geo_core::{GeoPoint, GeoVector};
use math_core::Angle;

pub struct KeyholeZone {
    pub(crate) symmetric: SymmetricSectorZone,
    inner_radius: f64,
}

impl KeyholeZone {
    pub fn new(
        shape: Shape,
        can_start_through_top: bool,
        arc_boundary: bool,
        loc: GeoPoint,
        radius: f64,
        angle: Angle,
    ) -> Self {
        Self {
            symmetric: SymmetricSectorZone::new_with_shape(
                shape,
                can_start_through_top,
                arc_boundary,
                loc,
                radius,
                angle,
            ),
            inner_radius: 500.0,
        }
    }

    pub fn create_custom_keyhole_zone(
        reference: GeoPoint,
        radius: f64,
        angle: Angle,
    ) -> Box<Self> {
        Box::new(Self::new(
            Shape::CUSTOM_KEYHOLE,
            true,
            true,
            reference,
            radius,
            angle,
        ))
    }

    pub fn create_daec_keyhole_zone(reference: GeoPoint) -> Box<Self> {
        Box::new(Self::new(
            Shape::DAEC_KEYHOLE,
            true,
            true,
            reference,
            10000.0,
            Angle::quarter_circle(),
        ))
    }

    pub fn create_bga_fixed_course_zone(reference: GeoPoint) -> Box<Self> {
        Box::new(Self::new(
            Shape::BGAFIXEDCOURSE,
            true,
            true,
            reference,
            20000.0,
            Angle::quarter_circle(),
        ))
    }

    pub fn create_bga_enhanced_option_zone(reference: GeoPoint) -> Box<Self> {
        Box::new(Self::new(
            Shape::BGAENHANCEDOPTION,
            true,
            true,
            reference,
            10000.0,
            Angle::half_circle(),
        ))
    }

    pub fn get_start_radial(&self) -> Angle {
        self.symmetric.get_start_radial()
    }

    pub fn get_end_radial(&self) -> Angle {
        self.symmetric.get_end_radial()
    }

    pub fn get_sector_angle(&self) -> Angle {
        self.symmetric.get_sector_angle()
    }

    pub fn get_inner_radius(&self) -> f64 {
        self.inner_radius
    }

    pub fn set_inner_radius(&mut self, radius: f64) {
        self.inner_radius = radius;
    }

    pub fn get_radius(&self) -> f64 {
        self.symmetric.get_radius()
    }

    pub(crate) fn clone_fields_with_reference(&self, reference: GeoPoint) -> Self {
        Self {
            symmetric: self.symmetric.clone_fields_with_reference(reference),
            inner_radius: self.inner_radius,
        }
    }
}

impl ObservationZone for KeyholeZone {
    fn shape(&self) -> Shape {
        self.symmetric.shape()
    }

    fn is_in_sector(&self, location: GeoPoint) -> bool {
        let f = GeoVector::from_points(&self.symmetric.sector.base.reference, &location);
        f.distance <= self.inner_radius
            || (f.distance <= self.symmetric.sector.base.radius
                && self.symmetric.is_angle_in_sector(f.bearing))
    }

    fn can_start_through_top(&self) -> bool {
        self.symmetric.can_start_through_top()
    }

    fn transition_constraint(&self, location: GeoPoint, last_location: GeoPoint) -> bool {
        self.symmetric.transition_constraint(location, last_location)
    }

    fn get_boundary(&self) -> Boundary {
        let mut boundary = Boundary::new();
        boundary.push_front(self.symmetric.get_sector_start());
        boundary.push_front(self.symmetric.get_sector_end());

        let reference = self.symmetric.get_reference();
        boundary.generate_arc_excluding(
            reference,
            self.symmetric.get_radius(),
            self.symmetric.get_start_radial(),
            self.symmetric.get_end_radial(),
        );

        let small_radius = self.inner_radius;
        let mut small_vector = GeoVector::new(small_radius, self.symmetric.get_start_radial());
        boundary.push_front(small_vector.end_point(&reference));
        small_vector.bearing = self.symmetric.get_end_radial();
        boundary.push_front(small_vector.end_point(&reference));
        boundary.generate_arc_excluding(
            reference,
            small_radius,
            self.symmetric.get_end_radial(),
            self.symmetric.get_start_radial(),
        );
        boundary
    }

    fn score_adjustment(&self) -> f64 {
        self.inner_radius
    }
}

impl ObservationZonePoint for KeyholeZone {
    fn set_legs(&mut self, previous: Option<GeoPoint>, next: Option<GeoPoint>) {
        self.symmetric.set_legs(previous, next);
    }

    fn equals(&self, other: &dyn ObservationZonePoint) -> bool {
        base_equals(self, other)
            && other
                .as_any()
                .downcast_ref::<KeyholeZone>()
                .is_some_and(|z| {
                    self.symmetric.sector.base.get_radius() == z.symmetric.sector.base.get_radius()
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
