// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use math_core::{Angle, is_finite};
use crate::GeoVector;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GeoPoint {
    pub longitude: Angle,
    pub latitude: Angle,
}

impl GeoPoint {
    pub const fn new(longitude: Angle, latitude: Angle) -> Self {
        Self { longitude, latitude }
    }

    pub const fn zero() -> Self {
        Self { longitude: Angle::zero(), latitude: Angle::zero() }
    }

    pub const fn invalid() -> Self {
        Self { longitude: Angle::zero(), latitude: Angle::full_circle() }
    }

    pub fn set_invalid(&mut self) {
        self.longitude = Angle::zero();
        self.latitude = Angle::full_circle();
    }

    pub fn is_valid(&self) -> bool {
        self.latitude <= Angle::half_circle()
    }

    pub fn check(&self) -> bool {
        is_finite(self.longitude.native_value()) &&
            self.longitude >= -Angle::half_circle() &&
            self.longitude <= Angle::half_circle() &&
            is_finite(self.latitude.native_value()) &&
            self.latitude >= -Angle::quarter_circle() &&
            self.latitude <= Angle::quarter_circle()
    }

    pub fn normalize(&mut self) -> &mut Self {
        self.longitude = self.longitude.as_delta();
        if self.latitude < -Angle::quarter_circle() {
            self.latitude = -Angle::quarter_circle();
        } else if self.latitude > Angle::quarter_circle() {
            self.latitude = Angle::quarter_circle();
        }
        self
    }

    pub fn parametric(&self, delta: &GeoPoint, t: f64) -> GeoPoint {
        *self + (*delta * t)
    }

    pub fn interpolate(&self, end: &GeoPoint, t: f64) -> GeoPoint {
        *self + (*end - *self) * t
    }

    pub fn distance(&self, other: &GeoPoint) -> f64 {
        crate::distance(self, other)
    }

    pub fn bearing(&self, other: &GeoPoint) -> Angle {
        crate::bearing(self, other)
    }

    pub fn distance_bearing(&self, other: &GeoPoint) -> GeoVector {
        let mut distance = 0.0;
        let mut bearing = Angle::zero();
        crate::distance_bearing(self, other, Some(&mut distance), Some(&mut bearing));
        GeoVector::new(distance, bearing)
    }

    pub fn distance_s(&self, other: &GeoPoint) -> f64 {
        let (d, _) = crate::simplified_math::distance_bearing_s_double(self, other);
        d
    }

    pub fn bearing_s(&self, other: &GeoPoint) -> Angle {
        let (_, b) = crate::simplified_math::distance_bearing_s_double(self, other);
        b.unwrap_or(Angle::zero())
    }

    pub fn distance_bearing_s(&self, other: &GeoPoint) -> GeoVector {
        let (d, b) = crate::simplified_math::distance_bearing_s_double(self, other);
        GeoVector::new(d, b.unwrap_or(Angle::zero()))
    }

    pub fn projected_distance(&self, from: &GeoPoint, to: &GeoPoint) -> f64 {
        crate::projected_distance(from, to, self)
    }

    pub fn intermediate_point(&self, destination: &GeoPoint, distance: f64) -> GeoPoint {
        crate::intermediate_point(self, destination, distance)
    }

    pub fn middle(&self, other: &GeoPoint) -> GeoPoint {
        crate::middle(self, other)
    }
}

impl std::ops::Mul<f64> for GeoPoint {
    type Output = Self;
    fn mul(self, x: f64) -> Self {
        Self {
            longitude: self.longitude * x,
            latitude: self.latitude * x,
        }
    }
}

impl std::ops::Add<GeoPoint> for GeoPoint {
    type Output = Self;
    fn add(self, delta: GeoPoint) -> Self {
        Self {
            longitude: self.longitude + delta.longitude,
            latitude: self.latitude + delta.latitude,
        }
    }
}

impl std::ops::AddAssign<GeoPoint> for GeoPoint {
    fn add_assign(&mut self, delta: GeoPoint) {
        self.longitude += delta.longitude;
        self.latitude += delta.latitude;
    }
}

impl std::ops::Sub<GeoPoint> for GeoPoint {
    type Output = Self;
    fn sub(self, delta: GeoPoint) -> Self {
        let mut res = Self {
            longitude: self.longitude - delta.longitude,
            latitude: self.latitude - delta.latitude,
        };
        res.normalize();
        res
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AGeoPoint {
    pub point: GeoPoint,
    pub altitude: f64,
}

impl AGeoPoint {
    pub const fn new(point: GeoPoint, altitude: f64) -> Self {
        Self { point, altitude }
    }
}
