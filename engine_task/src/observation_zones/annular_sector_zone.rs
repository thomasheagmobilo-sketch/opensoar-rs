// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use std::any::Any;

use super::observation_zone_point::{base_equals, random_point_in_sector};
use super::{Boundary, ObservationZone, ObservationZonePoint, SectorZone, Shape};
use geo_core::{GeoPoint, GeoVector};
use math_core::Angle;

pub struct AnnularSectorZone {
    pub(crate) sector: SectorZone,
    inner_radius: f64,
}

impl AnnularSectorZone {
    pub fn new(
        loc: GeoPoint,
        radius_outer: f64,
        start_radial: Angle,
        end_radial: Angle,
        inner_radius: f64,
    ) -> Self {
        let mut result = Self::new_with_shape(
            Shape::ANNULAR_SECTOR,
            true,
            true,
            loc,
            radius_outer,
            start_radial,
            end_radial,
            inner_radius,
        );
        result.update_sector();
        result
    }

    pub fn new_default(loc: GeoPoint) -> Self {
        Self::new(loc, 10000.0, Angle::zero(), Angle::full_circle(), 0.0)
    }

    #[allow(clippy::too_many_arguments)] // API 1:1 zu C++-Signatur
    pub fn new_with_shape(
        shape: Shape,
        can_start_through_top: bool,
        arc_boundary: bool,
        loc: GeoPoint,
        radius_outer: f64,
        start_radial: Angle,
        end_radial: Angle,
        inner_radius: f64,
    ) -> Self {
        Self {
            sector: SectorZone::new_with_shape(
                shape,
                can_start_through_top,
                arc_boundary,
                loc,
                radius_outer,
                start_radial,
                end_radial,
            ),
            inner_radius,
        }
    }

    pub fn set_inner_radius(&mut self, new_radius: f64) {
        self.inner_radius = new_radius;
        if new_radius > self.sector.base.radius {
            self.sector.base.set_radius(new_radius);
        }
        self.sector.update_sector();
    }

    /// k2d: `SectorZone::SetStartRadial` (nicht virtuell) auf dem Sektoranteil, wie ihn die tsk-Deserialisierung ueber `SectorZone *` aufruft
    pub fn set_start_radial(&mut self, x: Angle) {
        self.sector.set_start_radial(x);
    }

    /// k2d: `SectorZone::SetEndRadial` (nicht virtuell), siehe `set_start_radial`
    pub fn set_end_radial(&mut self, x: Angle) {
        self.sector.set_end_radial(x);
    }

    pub fn get_start_radial(&self) -> Angle {
        self.sector.get_start_radial()
    }

    pub fn get_end_radial(&self) -> Angle {
        self.sector.get_end_radial()
    }

    pub fn get_inner_radius(&self) -> f64 {
        self.inner_radius
    }

    pub fn set_radius(&mut self, new_radius: f64) {
        self.sector.base.set_radius(new_radius);
        if new_radius < self.inner_radius {
            self.inner_radius = new_radius;
        }
        self.sector.update_sector();
    }

    pub fn get_radius(&self) -> f64 {
        self.sector.get_radius()
    }

    pub fn update_sector(&mut self) {
        self.sector.update_sector();
    }

    pub(crate) fn clone_fields_with_reference(&self, reference: GeoPoint) -> Self {
        Self {
            sector: self.sector.clone_fields_with_reference(reference),
            inner_radius: self.inner_radius,
        }
    }
}

impl ObservationZone for AnnularSectorZone {
    fn shape(&self) -> Shape {
        self.sector.shape()
    }

    fn is_in_sector(&self, location: GeoPoint) -> bool {
        let f = GeoVector::from_points(&self.sector.base.reference, &location);
        f.distance <= self.sector.base.radius
            && f.distance >= self.inner_radius
            && self.sector.is_angle_in_sector(f.bearing)
    }

    fn can_start_through_top(&self) -> bool {
        self.sector.can_start_through_top()
    }

    fn transition_constraint(&self, location: GeoPoint, last_location: GeoPoint) -> bool {
        self.sector.transition_constraint(location, last_location)
    }

    #[allow(clippy::assign_op_pattern)] // bitgleich zu C++: Ausdruck wie Original
    fn get_boundary(&self) -> Boundary {
        let mut boundary = Boundary::new();

        let steps: u32 = 20;
        let delta = Angle::full_circle() / steps as f64;
        let start = self.sector.get_start_radial().as_bearing();
        let mut end = self.sector.get_end_radial().as_bearing();
        if end <= start + Angle::full_circle() / 512.0 {
            end = end + Angle::full_circle();
        }

        let reference = self.sector.get_reference();
        let inner_start =
            GeoVector::new(self.inner_radius, self.sector.get_start_radial()).end_point(&reference);
        let inner_end =
            GeoVector::new(self.inner_radius, self.sector.get_end_radial()).end_point(&reference);

        let mut inner_vector = GeoVector::new(self.inner_radius, start + delta);
        while inner_vector.bearing < end {
            boundary.push_front(inner_vector.end_point(&reference));
            inner_vector.bearing += delta;
        }

        boundary.push_front(inner_end);
        boundary.push_front(inner_start);

        let mut vector = GeoVector::new(self.sector.get_radius(), start + delta);
        while vector.bearing < end {
            boundary.push_front(vector.end_point(&reference));
            vector.bearing += delta;
        }

        boundary.push_front(self.sector.get_sector_end());
        boundary.push_front(self.sector.get_sector_start());
        boundary
    }

    fn score_adjustment(&self) -> f64 {
        0.0
    }
}

impl ObservationZonePoint for AnnularSectorZone {
    fn set_legs(&mut self, _previous: Option<GeoPoint>, _next: Option<GeoPoint>) {}

    fn equals(&self, other: &dyn ObservationZonePoint) -> bool {
        base_equals(self, other)
            && other
                .as_any()
                .downcast_ref::<AnnularSectorZone>()
                .is_some_and(|z| self.sector.sector_equals(&z.sector) && self.inner_radius == z.inner_radius)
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
