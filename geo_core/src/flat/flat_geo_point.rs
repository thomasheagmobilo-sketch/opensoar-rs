// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use math_core::{iround, ihypot};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct FlatGeoPoint {
    pub x: i32,
    pub y: i32,
}

impl FlatGeoPoint {
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    pub fn distance(&self, sp: &FlatGeoPoint) -> u32 {
        ihypot(self.x.wrapping_sub(sp.x), self.y.wrapping_sub(sp.y))
    }

    pub fn distance_squared(&self, sp: &FlatGeoPoint) -> u32 {
        let dx = self.x.wrapping_sub(sp.x) as u32;
        let dy = self.y.wrapping_sub(sp.y) as u32;
        dx.wrapping_mul(dx).wrapping_add(dy.wrapping_mul(dy))
    }

    pub fn scaled(&self, t: f64) -> Self {
        Self::new(iround(self.x as f64 * t), iround(self.y as f64 * t))
    }

    pub const fn cross_product(&self, other: FlatGeoPoint) -> i32 {
        self.x.wrapping_mul(other.y).wrapping_sub(other.x.wrapping_mul(self.y))
    }

    pub const fn dot_product(&self, other: FlatGeoPoint) -> i32 {
        self.x.wrapping_mul(other.x).wrapping_add(self.y.wrapping_mul(other.y))
    }

    pub fn sort(&self, sp: &FlatGeoPoint) -> bool {
        if self.x < sp.x {
            false
        } else if self.x == sp.x {
            self.y > sp.y
        } else {
            true
        }
    }

    pub const fn magnitude_squared(&self) -> i32 {
        self.x.wrapping_mul(self.x).wrapping_add(self.y.wrapping_mul(self.y))
    }
}

impl std::ops::Add for FlatGeoPoint {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self::new(self.x.wrapping_add(other.x), self.y.wrapping_add(other.y))
    }
}

impl std::ops::Sub for FlatGeoPoint {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Self::new(self.x.wrapping_sub(other.x), self.y.wrapping_sub(other.y))
    }
}

impl std::ops::Neg for FlatGeoPoint {
    type Output = Self;
    fn neg(self) -> Self {
        Self::new(-self.x, -self.y)
    }
}

impl std::ops::Div<i32> for FlatGeoPoint {
    type Output = Self;
    fn div(self, z: i32) -> Self {
        Self::new(self.x / z, self.y / z)
    }
}
