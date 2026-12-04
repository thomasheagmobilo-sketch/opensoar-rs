// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use math_core::{iround, ihypot};
use super::FlatGeoPoint;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlatRay {
    pub point: FlatGeoPoint,
    pub vector: FlatGeoPoint,
    pub fx: f64,
    pub fy: f64,
}

impl FlatRay {
    pub fn new(from: FlatGeoPoint, to: FlatGeoPoint) -> Self {
        let vector = to - from;
        Self {
            point: from,
            vector,
            fx: if vector.x != 0 { 1.0 / vector.x as f64 } else { 0.0 },
            fy: if vector.y != 0 { 1.0 / vector.y as f64 } else { 0.0 },
        }
    }

    pub fn magnitude(&self) -> u32 {
        ihypot(self.vector.x, self.vector.y)
    }

    fn intersects_ratio(&self, that: &FlatRay) -> (i32, i32) {
        let mut r = (0, 0);
        r.1 = self.vector.cross_product(that.vector);
        if r.1 == 0 {
            return r;
        }

        let delta = that.point - self.point;
        r.0 = delta.cross_product(that.vector);
        let sgn = |x: i32| if x >= 0 { 1 } else { -1 };
        if sgn(r.0) * sgn(r.1) < 0 || r.0.abs() > r.1.abs() {
            r.1 = 0;
            return r;
        }

        let ub = delta.cross_product(self.vector);
        if sgn(ub) * sgn(r.1) < 0 || ub.abs() > r.1.abs() {
            r.1 = 0;
            return r;
        }

        r
    }

    pub fn intersects(&self, that: &FlatRay) -> f64 {
        let r = self.intersects_ratio(that);
        if r.1 == 0 {
            -1.0
        } else {
            r.0 as f64 / r.1 as f64
        }
    }

    pub fn parametric(&self, t: f64) -> FlatGeoPoint {
        FlatGeoPoint::new(
            self.point.x + iround(self.vector.x as f64 * t),
            self.point.y + iround(self.vector.y as f64 * t),
        )
    }

    pub fn intersects_distinct(&self, that: &FlatRay) -> bool {
        let r = self.intersects_ratio(that);
        let sgn = |x: i32| if x >= 0 { 1 } else { -1 };
        r.1 != 0 && sgn(r.1) * r.0 > 0 && r.0.abs() < r.1.abs()
    }

    pub fn distinct_intersection(&self, that: &FlatRay) -> f64 {
        let r = self.intersects_ratio(that);
        let sgn = |x: i32| if x >= 0 { 1 } else { -1 };
        if r.1 != 0 && sgn(r.1) * r.0 > 0 && r.0.abs() < r.1.abs() {
            r.0 as f64 / r.1 as f64
        } else {
            -1.0
        }
    }
}
