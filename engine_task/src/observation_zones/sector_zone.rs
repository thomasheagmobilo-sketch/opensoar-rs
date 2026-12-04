// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use std::any::Any;

use super::observation_zone_point::{base_equals, random_point_in_sector};
use super::{Boundary, CylinderZone, ObservationZone, ObservationZonePoint, Shape};
use geo_core::{GeoPoint, GeoVector};
use math_core::Angle;

pub struct SectorZone {
    pub(crate) base: CylinderZone,
    pub(crate) arc_boundary: bool,
    pub(crate) sector_start: GeoPoint,
    pub(crate) sector_end: GeoPoint,
    pub(crate) start_radial: Angle,
    pub(crate) end_radial: Angle,
}

impl SectorZone {
    pub fn new(
        loc: GeoPoint,
        radius: f64,
        start_radial: Angle,
        end_radial: Angle,
    ) -> Self {
        // OpenSoar SectorZone.hpp:63: der öffentliche Konstruktor ruft UpdateSector()
        let mut result = Self::new_with_shape(
            Shape::SECTOR,
            true,
            true,
            loc,
            radius,
            start_radial,
            end_radial,
        );
        result.update_sector();
        result
    }

    pub fn new_with_shape(
        shape: Shape,
        can_start_through_top: bool,
        arc_boundary: bool,
        loc: GeoPoint,
        radius: f64,
        start_radial: Angle,
        end_radial: Angle,
    ) -> Self {
        Self {
            base: CylinderZone::new_with_shape(shape, can_start_through_top, loc, radius),
            arc_boundary,
            sector_start: GeoPoint::zero(),
            sector_end: GeoPoint::zero(),
            start_radial,
            end_radial,
        }
    }

    pub fn set_start_radial(&mut self, x: Angle) {
        self.start_radial = x;
        self.update_sector();
    }

    pub fn set_end_radial(&mut self, x: Angle) {
        self.end_radial = x;
        self.update_sector();
    }

    pub fn get_start_radial(&self) -> Angle {
        self.start_radial
    }

    pub fn get_end_radial(&self) -> Angle {
        self.end_radial
    }

    pub fn get_sector_start(&self) -> GeoPoint {
        self.sector_start
    }

    pub fn get_sector_end(&self) -> GeoPoint {
        self.sector_end
    }

    pub fn get_radius(&self) -> f64 {
        self.base.get_radius()
    }

    pub fn get_reference(&self) -> GeoPoint {
        self.base.get_reference()
    }

    pub fn distance_to(&self, reference: GeoPoint) -> f64 {
        self.base.distance_to(reference)
    }

    pub fn set_radius(&mut self, new_radius: f64) {
        self.base.set_radius(new_radius);
        self.update_sector();
    }

    pub fn update_sector(&mut self) {
        let reference = self.base.reference;
        let radius = self.base.radius;
        self.sector_start = GeoVector::new(radius, self.start_radial).end_point(&reference);
        self.sector_end = GeoVector::new(radius, self.end_radial).end_point(&reference);
    }

    pub fn is_angle_in_sector(&self, that: Angle) -> bool {
        if (self.end_radial - self.start_radial).as_bearing() <= Angle::full_circle() / 512.0 {
            return true;
        }
        that.between(self.start_radial, self.end_radial)
    }

    pub(crate) fn sector_equals(&self, other: &SectorZone) -> bool {
        self.base.get_radius() == other.base.get_radius()
            && self.start_radial == other.start_radial
            && self.end_radial == other.end_radial
    }

    pub(crate) fn clone_fields_with_reference(&self, reference: GeoPoint) -> Self {
        Self {
            base: self.base.clone_fields_with_reference(reference),
            arc_boundary: self.arc_boundary,
            sector_start: self.sector_start,
            sector_end: self.sector_end,
            start_radial: self.start_radial,
            end_radial: self.end_radial,
        }
    }
}

impl ObservationZone for SectorZone {
    fn shape(&self) -> Shape {
        self.base.shape()
    }

    fn is_in_sector(&self, location: GeoPoint) -> bool {
        let f = GeoVector::from_points(&self.base.reference, &location);
        f.distance <= self.base.radius && self.is_angle_in_sector(f.bearing)
    }

    fn can_start_through_top(&self) -> bool {
        self.base.can_start_through_top()
    }

    fn transition_constraint(&self, _location: GeoPoint, _last_location: GeoPoint) -> bool {
        true
    }

    fn get_boundary(&self) -> Boundary {
        let mut boundary = Boundary::new();
        if self.arc_boundary {
            boundary.generate_arc_excluding(
                self.base.reference,
                self.base.radius,
                self.start_radial,
                self.end_radial,
            );
        }
        boundary.push_front(self.sector_end);
        boundary.push_front(self.sector_start);
        boundary.push_front(self.base.reference);
        boundary
    }

    fn score_adjustment(&self) -> f64 {
        0.0
    }
}

impl ObservationZonePoint for SectorZone {
    fn set_legs(&mut self, _previous: Option<GeoPoint>, _next: Option<GeoPoint>) {}

    fn equals(&self, other: &dyn ObservationZonePoint) -> bool {
        base_equals(self, other)
            && other
                .as_any()
                .downcast_ref::<SectorZone>()
                .is_some_and(|z| self.sector_equals(z))
    }

    fn get_random_point_in_sector(&self, mag: f64) -> GeoPoint {
        random_point_in_sector(self, self.base.radius, mag)
    }

    fn clone_with_reference(&self, reference: GeoPoint) -> Box<dyn ObservationZonePoint> {
        Box::new(self.clone_fields_with_reference(reference))
    }

    fn get_reference(&self) -> GeoPoint {
        self.base.reference
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
