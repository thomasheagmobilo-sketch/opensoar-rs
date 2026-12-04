// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use math_core::Angle;
use crate::GeoPoint;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GeoVector {
    pub distance: f64,
    pub bearing: Angle,
}

impl GeoVector {
    pub const fn new(distance: f64, bearing: Angle) -> Self {
        Self { distance, bearing }
    }

    pub fn from_points(source: &GeoPoint, target: &GeoPoint) -> Self {
        source.distance_bearing(target)
    }

    pub const fn zero() -> Self {
        Self { distance: 0.0, bearing: Angle::zero() }
    }

    pub const fn invalid() -> Self {
        Self { distance: -1.0, bearing: Angle::zero() }
    }

    pub fn end_point(&self, source: &GeoPoint) -> GeoPoint {
        if self.distance <= 0.0 {
            return *source;
        }
        crate::find_latitude_longitude(source, self.bearing, self.distance)
    }

    pub fn mid_point(&self, source: &GeoPoint) -> GeoPoint {
        if self.distance <= 0.0 {
            return *source;
        }
        crate::find_latitude_longitude(source, self.bearing, self.distance / 2.0)
    }

    pub const fn is_valid(&self) -> bool {
        self.distance >= 0.0
    }

    pub fn set_invalid(&mut self) {
        self.distance = -1.0;
    }
}
