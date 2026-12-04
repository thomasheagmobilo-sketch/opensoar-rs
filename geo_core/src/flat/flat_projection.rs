// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use math_core::{Angle, iround};
use crate::{GeoBounds, GeoPoint, FAISphere};
use super::{FlatBoundingBox, FlatGeoPoint, FlatPoint};

const FIXED_SCALE: f64 = 57296.0;
const INV_SCALE: f64 = 1.0 / 57296.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlatProjection {
    pub center: GeoPoint,
    pub cos: f64,
    pub r_cos: f64,
    pub approx_scale: f64,
}

impl Default for FlatProjection {
    fn default() -> Self {
        Self {
            center: GeoPoint::zero(),
            cos: 0.0,
            r_cos: 0.0,
            approx_scale: 0.0,
        }
    }
}

impl FlatProjection {
    pub fn new(center: GeoPoint) -> Self {
        let mut result = Self::default();
        result.set_center(center);
        result
    }

    pub fn is_valid(&self) -> bool {
        self.center.is_valid()
    }

    pub fn set_invalid(&mut self) {
        self.center = GeoPoint::invalid();
    }

    pub fn set_center(&mut self, center: GeoPoint) {
        self.center = center;
        let mut cos = center.latitude.fastcosine() * FIXED_SCALE;
        if cos < 0.01 {
            cos = 0.01;
        }
        self.cos = cos;
        self.r_cos = 1.0 / cos;
        self.approx_scale = self
            .unproject_integer(FlatGeoPoint::new(0, -1))
            .distance_s(&self.unproject_integer(FlatGeoPoint::new(0, 1)))
            / 2.0;
    }

    pub fn project_float(&self, tp: &GeoPoint) -> FlatPoint {
        FlatPoint::new(
            (tp.longitude - self.center.longitude).as_delta().native_value() * self.cos,
            (tp.latitude - self.center.latitude).as_delta().native_value() * FIXED_SCALE,
        )
    }

    pub fn unproject_float(&self, fp: FlatPoint) -> GeoPoint {
        GeoPoint::new(
            (Angle::native(fp.x * self.r_cos) + self.center.longitude).as_delta(),
            (Angle::native(fp.y * INV_SCALE) + self.center.latitude).as_delta(),
        )
    }

    pub fn project_integer(&self, tp: &GeoPoint) -> FlatGeoPoint {
        let f = self.project_float(tp);
        FlatGeoPoint::new(iround(f.x), iround(f.y))
    }

    pub fn unproject_integer(&self, fp: FlatGeoPoint) -> GeoPoint {
        GeoPoint::new(
            Angle::native(fp.x as f64 * self.r_cos) + self.center.longitude,
            Angle::native(fp.y as f64 * INV_SCALE) + self.center.latitude,
        )
    }

    pub fn project(&self, bb: &GeoBounds) -> FlatBoundingBox {
        let mut fb = FlatBoundingBox::new(
            self.project_integer(&bb.get_south_west()),
            self.project_integer(&bb.get_north_east()),
        );
        fb.expand_by_one();
        fb
    }

    pub fn project_square(&self, center: GeoPoint, radius: f64) -> FlatBoundingBox {
        let flat_center = self.project_integer(&center);
        let flat_radius = self.project_range_integer(radius);
        FlatBoundingBox::from_center(flat_center, flat_radius as u32)
    }

    pub fn unproject_bounds(&self, bb: &FlatBoundingBox) -> GeoBounds {
        GeoBounds::from_nw_se(
            self.unproject_integer(bb.get_top_left()),
            self.unproject_integer(bb.get_bottom_right()),
        )
    }

    pub fn project_range_float(&self, range: f64) -> f64 {
        FAISphere::earth_distance_to_angle(range).native_value() * FIXED_SCALE
    }

    pub fn project_range_integer(&self, range: f64) -> i32 {
        iround(self.project_range_float(range))
    }

    pub fn get_center(&self) -> GeoPoint {
        self.center
    }

    pub fn get_approximate_scale(&self) -> f64 {
        self.approx_scale
    }
}
