// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use math_core::{Angle, AngleRange};
use crate::GeoPoint;

#[allow(clippy::approx_constant)] // bitgleich zu C++: Literal muss exakt bleiben
const M_2PI: f64 = 6.28318530718;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GeoBounds {
    longitude: AngleRange,
    latitude: AngleRange,
}

impl GeoBounds {
    pub const fn new_default() -> Self {
        Self {
            longitude: AngleRange::new(Angle::zero(), Angle::zero()),
            latitude: AngleRange::new(Angle::zero(), Angle::zero()),
        }
    }

    pub const fn from_point(pt: GeoPoint) -> Self {
        Self {
            longitude: AngleRange::new(pt.longitude, pt.longitude),
            latitude: AngleRange::new(pt.latitude, pt.latitude),
        }
    }

    pub const fn from_nw_se(north_west: GeoPoint, south_east: GeoPoint) -> Self {
        Self {
            longitude: AngleRange::new(north_west.longitude, south_east.longitude),
            latitude: AngleRange::new(south_east.latitude, north_west.latitude),
        }
    }

    pub const fn from_angles(north: Angle, east: Angle, south: Angle, west: Angle) -> Self {
        Self {
            longitude: AngleRange::new(west, east),
            latitude: AngleRange::new(south, north),
        }
    }

    pub const fn invalid() -> Self {
        Self::from_point(GeoPoint::invalid())
    }

    pub fn set_invalid(&mut self) {
        self.latitude.end = Angle::full_circle();
    }

    pub const fn get_west(&self) -> Angle {
        self.longitude.start
    }

    pub const fn get_east(&self) -> Angle {
        self.longitude.end
    }

    pub const fn get_south(&self) -> Angle {
        self.latitude.start
    }

    pub const fn get_north(&self) -> Angle {
        self.latitude.end
    }

    pub fn get_north_west(&self) -> GeoPoint {
        GeoPoint::new(self.get_west(), self.get_north())
    }

    pub fn get_north_east(&self) -> GeoPoint {
        GeoPoint::new(self.get_east(), self.get_north())
    }

    pub fn get_south_west(&self) -> GeoPoint {
        GeoPoint::new(self.get_west(), self.get_south())
    }

    pub fn get_south_east(&self) -> GeoPoint {
        GeoPoint::new(self.get_east(), self.get_south())
    }

    pub fn is_valid(&self) -> bool {
        self.latitude.end <= Angle::half_circle()
    }

    pub fn check(&self) -> bool {
        self.get_south_west().check() && self.get_north_east().check() &&
            self.get_north() >= self.get_south()
    }

    pub fn is_empty(&self) -> bool {
        self.longitude.is_empty() || self.latitude.is_empty()
    }

    pub fn get_width(&self) -> Angle {
        self.longitude.get_length()
    }

    pub fn get_height(&self) -> Angle {
        self.latitude.get_length()
    }

    pub fn get_geo_width(&self) -> f64 {
        let middle_latitude = self.latitude.get_middle();
        GeoPoint::new(self.get_west(), middle_latitude)
            .distance(&GeoPoint::new(self.get_east(), middle_latitude))
    }

    pub fn get_geo_height(&self) -> f64 {
        self.get_north_west().distance(&self.get_south_west())
    }

    pub fn extend(&mut self, pt: GeoPoint) -> bool {
        if !pt.is_valid() {
            return false;
        }

        if self.is_valid() {
            let a = self.longitude.extend(pt.longitude);
            let b = self.latitude.extend(pt.latitude);
            a || b
        } else {
            *self = Self::from_point(pt);
            true
        }
    }

    pub fn is_inside_angle(&self, longitude: Angle, latitude: Angle) -> bool {
        self.longitude.is_inside(longitude) && self.latitude.is_inside(latitude)
    }

    pub fn is_inside_point(&self, pt: GeoPoint) -> bool {
        self.is_inside_angle(pt.longitude, pt.latitude)
    }

    pub fn is_inside_bounds(&self, interior: &GeoBounds) -> bool {
        self.longitude.is_inside_range(&interior.longitude) &&
            self.latitude.is_inside_range(&interior.latitude)
    }

    pub fn overlaps(&self, other: &GeoBounds) -> bool {
        self.longitude.overlaps(&other.longitude) && self.latitude.overlaps(&other.latitude)
    }

    pub fn intersect_with(&mut self, other: &GeoBounds) -> bool {
        self.longitude.intersect_with(&other.longitude) &&
            self.latitude.intersect_with(&other.latitude)
    }

    pub fn get_center(&self) -> GeoPoint {
        if !self.check() {
            return GeoPoint::invalid();
        }
        if self.get_west().radians_value() < -M_2PI ||
            self.get_west().radians_value() > M_2PI {
            return GeoPoint::invalid();
        }

        GeoPoint::new(self.longitude.get_middle().as_delta(), self.latitude.get_middle())
    }

    pub fn scale(&self, factor: f64) -> GeoBounds {
        if !self.is_valid() {
            return Self::invalid();
        }

        let diff_lat_half = (self.get_height() / 2.0) * (factor - 1.0);
        let diff_lon_half = (self.get_width() / 2.0) * (factor - 1.0);

        let mut br = *self;
        br.longitude.end += diff_lon_half;
        br.longitude.start -= diff_lon_half;
        br.latitude.end += diff_lat_half;
        br.latitude.start -= diff_lat_half;

        br
    }
}
