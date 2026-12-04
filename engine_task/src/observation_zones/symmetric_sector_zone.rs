// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use std::any::Any;

use super::observation_zone_point::{base_equals, random_point_in_sector};
use super::{Boundary, ObservationZone, ObservationZonePoint, SectorZone, Shape};
use geo_core::GeoPoint;
use math_core::Angle;

pub struct SymmetricSectorZone {
    pub(crate) sector: SectorZone,
    sector_angle: Angle,
}

impl SymmetricSectorZone {
    pub fn new(loc: GeoPoint, radius: f64) -> Self {
        let mut result = Self::new_with_shape(
            Shape::SYMMETRIC_QUADRANT,
            true,
            true,
            loc,
            radius,
            Angle::quarter_circle(),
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
        angle: Angle,
    ) -> Self {
        Self {
            sector: SectorZone::new_with_shape(
                shape,
                can_start_through_top,
                arc_boundary,
                loc,
                radius,
                Angle::zero(),
                Angle::full_circle(),
            ),
            sector_angle: angle,
        }
    }

    pub fn create_fai_sector_zone(loc: GeoPoint, is_turnpoint: bool) -> Box<Self> {
        let radius = if is_turnpoint { 10000.0 } else { 1000.0 };
        let mut oz = Self::new_with_shape(
            Shape::FAI_SECTOR,
            true,
            false,
            loc,
            radius,
            Angle::quarter_circle(),
        );
        oz.update_sector();
        Box::new(oz)
    }

    pub fn create_bga_start_sector_zone(loc: GeoPoint) -> Box<Self> {
        let mut oz = Self::new_with_shape(
            Shape::BGA_START,
            true,
            true,
            loc,
            5000.0,
            Angle::half_circle(),
        );
        oz.update_sector();
        Box::new(oz)
    }

    pub fn get_sector_angle(&self) -> Angle {
        self.sector_angle
    }

    pub fn set_sector_angle(&mut self, angle: Angle) {
        self.sector_angle = angle;
        self.update_sector();
    }

    pub fn get_start_radial(&self) -> Angle {
        self.sector.get_start_radial()
    }

    pub fn get_end_radial(&self) -> Angle {
        self.sector.get_end_radial()
    }

    pub fn set_start_radial(&mut self, x: Angle) {
        self.sector.set_start_radial(x);
    }

    pub fn set_end_radial(&mut self, x: Angle) {
        self.sector.set_end_radial(x);
    }

    pub fn get_sector_start(&self) -> GeoPoint {
        self.sector.get_sector_start()
    }

    pub fn get_sector_end(&self) -> GeoPoint {
        self.sector.get_sector_end()
    }

    pub fn get_radius(&self) -> f64 {
        self.sector.get_radius()
    }

    pub fn get_reference(&self) -> GeoPoint {
        self.sector.get_reference()
    }

    pub fn distance_to(&self, reference: GeoPoint) -> f64 {
        self.sector.distance_to(reference)
    }

    pub fn set_radius(&mut self, new_radius: f64) {
        self.sector.set_radius(new_radius);
    }

    pub fn update_sector(&mut self) {
        self.sector.update_sector();
    }

    pub fn is_angle_in_sector(&self, that: Angle) -> bool {
        self.sector.is_angle_in_sector(that)
    }

    pub(crate) fn clone_fields_with_reference(&self, reference: GeoPoint) -> Self {
        Self {
            sector: self.sector.clone_fields_with_reference(reference),
            sector_angle: self.sector_angle,
        }
    }
}

impl ObservationZone for SymmetricSectorZone {
    fn shape(&self) -> Shape {
        self.sector.shape()
    }

    fn is_in_sector(&self, location: GeoPoint) -> bool {
        self.sector.is_in_sector(location)
    }

    fn can_start_through_top(&self) -> bool {
        self.sector.can_start_through_top()
    }

    fn transition_constraint(&self, location: GeoPoint, last_location: GeoPoint) -> bool {
        self.sector.transition_constraint(location, last_location)
    }

    fn get_boundary(&self) -> Boundary {
        self.sector.get_boundary()
    }

    fn score_adjustment(&self) -> f64 {
        self.sector.score_adjustment()
    }
}

impl ObservationZonePoint for SymmetricSectorZone {
    fn set_legs(&mut self, previous: Option<GeoPoint>, next: Option<GeoPoint>) {
        let bi_sector = match (previous, next) {
            (Some(previous), None) => self.get_reference().bearing(&previous).reciprocal(),
            (Some(previous), Some(next)) => self
                .get_reference()
                .bearing(&previous)
                .half_angle(self.get_reference().bearing(&next)),
            (None, Some(next)) => self.get_reference().bearing(&next).reciprocal(),
            (None, None) => Angle::zero(),
        };

        let half = self.sector_angle.half();
        self.set_start_radial((bi_sector - half).as_bearing());
        self.set_end_radial((bi_sector + half).as_bearing());
    }

    fn equals(&self, other: &dyn ObservationZonePoint) -> bool {
        base_equals(self, other)
            && other
                .as_any()
                .downcast_ref::<SymmetricSectorZone>()
                .is_some_and(|z| {
                    self.sector.base.get_radius() == z.sector.base.get_radius()
                        && self.sector_angle == z.sector_angle
                })
    }

    fn get_random_point_in_sector(&self, mag: f64) -> GeoPoint {
        random_point_in_sector(self, self.sector.base.radius, mag)
    }

    fn clone_with_reference(&self, reference: GeoPoint) -> Box<dyn ObservationZonePoint> {
        Box::new(self.clone_fields_with_reference(reference))
    }

    fn get_reference(&self) -> GeoPoint {
        self.sector.get_reference()
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
