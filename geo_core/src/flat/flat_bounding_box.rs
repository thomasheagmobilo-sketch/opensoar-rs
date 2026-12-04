// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use math_core::{ihypot, square};
use super::{FlatGeoPoint, FlatRay};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct FlatBoundingBox {
    pub lower_left: FlatGeoPoint,
    pub upper_right: FlatGeoPoint,
}

fn distance_1d(a1: i32, a2: i32, b1: i32, b2: i32) -> u32 {
    if a2 < b1 {
        b1.wrapping_sub(a2) as u32
    } else if a1 >= b2 {
        a1.wrapping_sub(b2) as u32
    } else {
        0
    }
}

impl FlatBoundingBox {
    pub const fn new(lower_left: FlatGeoPoint, upper_right: FlatGeoPoint) -> Self {
        Self { lower_left, upper_right }
    }

    pub fn from_center(loc: FlatGeoPoint, range: u32) -> Self {
        let r = range as i32;
        Self::new(
            FlatGeoPoint::new(loc.x.wrapping_sub(r), loc.y.wrapping_sub(r)),
            FlatGeoPoint::new(loc.x.wrapping_add(r), loc.y.wrapping_add(r)),
        )
    }

    pub fn from_points(points: &[FlatGeoPoint]) -> Self {
        let mut result = Self::new(points[0], points[0]);
        for &p in &points[1..] {
            result.expand(p);
        }
        result
    }

    pub const fn get_lower_left(&self) -> FlatGeoPoint {
        self.lower_left
    }

    pub const fn get_upper_right(&self) -> FlatGeoPoint {
        self.upper_right
    }

    pub const fn get_left(&self) -> i32 {
        self.lower_left.x
    }

    pub const fn get_top(&self) -> i32 {
        self.upper_right.y
    }

    pub const fn get_right(&self) -> i32 {
        self.upper_right.x
    }

    pub const fn get_bottom(&self) -> i32 {
        self.lower_left.y
    }

    pub const fn get_top_left(&self) -> FlatGeoPoint {
        FlatGeoPoint::new(self.get_left(), self.get_top())
    }

    pub const fn get_bottom_right(&self) -> FlatGeoPoint {
        FlatGeoPoint::new(self.get_right(), self.get_bottom())
    }

    pub fn get_width(&self) -> u32 {
        self.get_right().wrapping_sub(self.get_left()) as u32
    }

    pub fn get_height(&self) -> u32 {
        self.get_top().wrapping_sub(self.get_bottom()) as u32
    }

    pub fn square_distance_to(&self, p: FlatGeoPoint) -> u32 {
        if self.is_inside(p) {
            return 0;
        }
        let dx = distance_1d(self.lower_left.x, self.upper_right.x, p.x, p.x);
        let dy = distance_1d(self.lower_left.y, self.upper_right.y, p.y, p.y);
        square(dx).wrapping_add(square(dy))
    }

    pub fn distance(&self, f: &FlatBoundingBox) -> u32 {
        let dx = distance_1d(
            self.lower_left.x, self.upper_right.x, f.lower_left.x, f.upper_right.x,
        );
        let dy = distance_1d(
            self.lower_left.y, self.upper_right.y, f.lower_left.y, f.upper_right.y,
        );
        ihypot(dx as i32, dy as i32)
    }

    pub fn is_inside(&self, loc: FlatGeoPoint) -> bool {
        if loc.x < self.lower_left.x {
            return false;
        }
        if loc.x > self.upper_right.x {
            return false;
        }
        if loc.y < self.lower_left.y {
            return false;
        }
        if loc.y > self.upper_right.y {
            return false;
        }
        true
    }

    pub fn intersects(&self, ray: &FlatRay) -> bool {
        let mut tmin: f64 = 0.0;
        let mut tmax: f64 = 1.0;

        if ray.vector.x == 0 {
            if ray.point.x < self.lower_left.x || ray.point.x > self.upper_right.x {
                return false;
            }
        } else {
            let mut t1 = (self.lower_left.x - ray.point.x) as f64 * ray.fx;
            let mut t2 = (self.upper_right.x - ray.point.x) as f64 * ray.fx;
            if t1 > t2 {
                std::mem::swap(&mut t1, &mut t2);
            }
            tmin = tmin.max(t1);
            tmax = tmax.min(t2);
            if tmin > tmax {
                return false;
            }
        }

        if ray.vector.y == 0 {
            if ray.point.y < self.lower_left.y || ray.point.y > self.upper_right.y {
                return false;
            }
        } else {
            let mut t1 = (self.lower_left.y - ray.point.y) as f64 * ray.fy;
            let mut t2 = (self.upper_right.y - ray.point.y) as f64 * ray.fy;
            if t1 > t2 {
                std::mem::swap(&mut t1, &mut t2);
            }
            tmin = tmin.max(t1);
            tmax = tmax.min(t2);
            if tmin > tmax {
                return false;
            }
        }
        true
    }

    pub fn get_center(&self) -> FlatGeoPoint {
        (self.lower_left + self.upper_right) / 2
    }

    pub fn overlaps(&self, other: &FlatBoundingBox) -> bool {
        if self.lower_left.x > other.upper_right.x {
            return false;
        }
        if self.upper_right.x < other.lower_left.x {
            return false;
        }
        if self.lower_left.y > other.upper_right.y {
            return false;
        }
        if self.upper_right.y < other.lower_left.y {
            return false;
        }
        true
    }

    pub fn expand(&mut self, p: FlatGeoPoint) {
        self.lower_left.x = self.lower_left.x.min(p.x);
        self.upper_right.x = self.upper_right.x.max(p.x);
        self.lower_left.y = self.lower_left.y.min(p.y);
        self.upper_right.y = self.upper_right.y.max(p.y);
    }

    pub fn merge(&mut self, p: &FlatBoundingBox) {
        self.lower_left.x = self.lower_left.x.min(p.lower_left.x);
        self.upper_right.x = self.upper_right.x.max(p.upper_right.x);
        self.lower_left.y = self.lower_left.y.min(p.lower_left.y);
        self.upper_right.y = self.upper_right.y.max(p.upper_right.y);
    }

    pub fn shift(&mut self, offset: FlatGeoPoint) {
        self.lower_left = self.lower_left + offset;
        self.upper_right = self.upper_right + offset;
    }

    pub fn grow(&mut self, delta: i32) -> &mut Self {
        self.lower_left.x = self.lower_left.x.wrapping_sub(delta);
        self.lower_left.y = self.lower_left.y.wrapping_sub(delta);
        self.upper_right.x = self.upper_right.x.wrapping_add(delta);
        self.upper_right.y = self.upper_right.y.wrapping_add(delta);
        self
    }

    pub fn expand_by_one(&mut self) {
        self.lower_left.x -= 1;
        self.upper_right.x += 1;
        self.lower_left.y -= 1;
        self.upper_right.y += 1;
    }
}
