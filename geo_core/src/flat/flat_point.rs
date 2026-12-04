// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use math_core::Angle;

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct FlatPoint {
    pub x: f64,
    pub y: f64,
}

impl FlatPoint {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub const fn cross_product(&self, p2: FlatPoint) -> f64 {
        self.x * p2.y - p2.x * self.y
    }

    pub fn multiply_y(&mut self, a: f64) {
        self.y *= a;
    }

    pub fn rotate(&mut self, angle: Angle) {
        let x = self.x;
        let y = self.y;
        let (sa, ca) = angle.sin_cos();
        self.x = x * ca - y * sa;
        self.y = x * sa + y * ca;
    }

    pub fn distance(&self, p: FlatPoint) -> f64 {
        (self.x - p.x).hypot(self.y - p.y)
    }

    pub fn magnitude(&self) -> f64 {
        self.x.hypot(self.y)
    }

    pub const fn dot_product(&self, other: FlatPoint) -> f64 {
        self.x * other.x + self.y * other.y
    }

    pub const fn scaled(&self, p: f64) -> Self {
        Self::new(self.x * p, self.y * p)
    }

    pub const fn half(&self) -> Self {
        Self::new(self.x / 2.0, self.y / 2.0)
    }
}

impl std::ops::Add for FlatPoint {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y)
    }
}

impl std::ops::AddAssign for FlatPoint {
    fn add_assign(&mut self, other: Self) {
        self.x += other.x;
        self.y += other.y;
    }
}

impl std::ops::Sub for FlatPoint {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y)
    }
}

impl std::ops::SubAssign for FlatPoint {
    fn sub_assign(&mut self, other: Self) {
        self.x -= other.x;
        self.y -= other.y;
    }
}

impl std::ops::Neg for FlatPoint {
    type Output = Self;
    fn neg(self) -> Self {
        Self::new(-self.x, -self.y)
    }
}

impl std::ops::Div<f64> for FlatPoint {
    type Output = Self;
    fn div(self, z: f64) -> Self {
        Self::new(self.x / z, self.y / z)
    }
}
