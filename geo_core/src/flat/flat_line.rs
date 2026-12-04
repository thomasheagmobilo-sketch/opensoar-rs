// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use math_core::Angle;
use super::FlatPoint;

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct FlatLine {
    pub a: FlatPoint,
    pub b: FlatPoint,
}

impl FlatLine {
    pub const fn new(a: FlatPoint, b: FlatPoint) -> Self {
        Self { a, b }
    }

    pub const fn get_vector(&self) -> FlatPoint {
        FlatPoint::new(self.b.x - self.a.x, self.b.y - self.a.y)
    }

    pub const fn get_squared_distance(&self) -> f64 {
        let v = self.get_vector();
        v.x * v.x + v.y * v.y
    }

    pub const fn get_middle(&self) -> FlatPoint {
        FlatPoint::new((self.a.x + self.b.x) / 2.0, (self.a.y + self.b.y) / 2.0)
    }

    pub const fn cross_product(&self) -> f64 {
        self.a.x * self.b.y - self.b.x * self.a.y
    }

    pub const fn locate_point(&self, p: FlatPoint) -> f64 {
        let v = self.get_vector();
        v.x * (p.y - self.a.y) - (p.x - self.a.x) * v.y
    }

    pub fn get_angle(&self) -> Angle {
        let v = self.get_vector();
        Angle::from_xy(v.x, v.y)
    }

    pub fn distance(&self) -> f64 {
        self.a.distance(self.b)
    }

    pub fn dot_product(&self, other: FlatLine) -> f64 {
        self.get_vector().dot_product(other.get_vector())
    }

    pub fn rotate(&mut self, theta: Angle) {
        self.a.rotate(theta);
        self.b.rotate(theta);
    }

    pub fn multiply_y(&mut self, factor: f64) {
        self.a.multiply_y(factor);
        self.b.multiply_y(factor);
    }

    pub fn intersect_origin_circle(&self, r: f64) -> Option<(FlatPoint, FlatPoint)> {
        let d = self.get_vector();
        let dr = self.get_squared_distance();
        let big_d = self.cross_product();

        let mut det = r * r * dr - big_d * big_d;
        if det < 0.0 {
            return None;
        }

        det = det.sqrt();
        let inv_dr = 1.0 / dr;
        let sign_dx = if d.y < 0.0 { -d.x } else { d.x };
        Some((
            FlatPoint::new(
                (big_d * d.y + sign_dx * det) * inv_dr,
                (-big_d * d.x + d.y.abs() * det) * inv_dr,
            ),
            FlatPoint::new(
                (big_d * d.y - sign_dx * det) * inv_dr,
                (-big_d * d.x - d.y.abs() * det) * inv_dr,
            ),
        ))
    }

    pub fn intersect_circle(&self, r: f64, c: FlatPoint) -> Option<(FlatPoint, FlatPoint)> {
        let that = Self::new(self.a - c, self.b - c);
        that.intersect_origin_circle(r).map(|(mut p1, mut p2)| {
            p1 += c;
            p2 += c;
            (p1, p2)
        })
    }
}

impl std::ops::Add<FlatPoint> for FlatLine {
    type Output = Self;
    fn add(self, delta: FlatPoint) -> Self {
        Self::new(self.a + delta, self.b + delta)
    }
}

impl std::ops::Sub<FlatPoint> for FlatLine {
    type Output = Self;
    fn sub(self, delta: FlatPoint) -> Self {
        Self::new(self.a - delta, self.b - delta)
    }
}
