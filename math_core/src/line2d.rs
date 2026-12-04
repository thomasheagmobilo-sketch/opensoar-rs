// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::fast_rotation::DoublePoint2D;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line2D {
    pub a: DoublePoint2D,
    pub b: DoublePoint2D,
}

impl Line2D {
    pub const fn new(a: DoublePoint2D, b: DoublePoint2D) -> Self {
        Self { a, b }
    }

    pub const fn get_vector(&self) -> DoublePoint2D {
        DoublePoint2D {
            x: self.b.x - self.a.x,
            y: self.b.y - self.a.y,
        }
    }

    pub fn get_squared_distance(&self) -> f64 {
        let v = self.get_vector();
        v.x * v.x + v.y * v.y
    }

    pub fn get_middle(&self) -> DoublePoint2D {
        DoublePoint2D {
            x: (self.a.x + self.b.x) / 2.0,
            y: (self.a.y + self.b.y) / 2.0,
        }
    }

    pub const fn normal(&self) -> DoublePoint2D {
        DoublePoint2D {
            x: self.a.y - self.b.y,
            y: self.b.x - self.a.x,
        }
    }

    // Line2D::DotProduct (Line2D.hpp:60) entfernt: im Original nicht uebersetzbar
    // (Point2D hat keinen Member DotProduct) und nirgends instanziiert.

    pub fn cross_product(&self) -> f64 {
        self.a.x * self.b.y - self.b.x * self.a.y
    }

    pub fn locate_point(&self, p: DoublePoint2D) -> f64 {
        let v = self.get_vector();
        let dp = DoublePoint2D { x: p.x - self.a.x, y: p.y - self.a.y };
        v.x * dp.y - dp.x * v.y
    }

    pub fn contains(&self, p: DoublePoint2D) -> bool {
        self.locate_point(p) == 0.0
    }

    pub fn interpolate(&self, ratio: f64) -> DoublePoint2D {
        DoublePoint2D {
            x: self.a.x * (1.0 - ratio) + self.b.x * ratio,
            y: self.a.y * (1.0 - ratio) + self.b.y * ratio,
        }
    }

    pub fn projected_ratio(&self, p: DoublePoint2D) -> f64 {
        let v = self.get_vector();
        let dp = DoublePoint2D { x: p.x - self.a.x, y: p.y - self.a.y };
        let dot = v.x * dp.x + v.y * dp.y;
        dot / self.get_squared_distance()
    }

    pub fn project(&self, p: DoublePoint2D) -> DoublePoint2D {
        self.interpolate(self.projected_ratio(p))
    }

    pub fn square_distance_to(&self, p: DoublePoint2D) -> f64 {
        let proj = self.project(p);
        let dx = p.x - proj.x;
        let dy = p.y - proj.y;
        dx * dx + dy * dy
    }
}
