// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use math_core::iround;
use std::ops::{Add, AddAssign, Div, Mul, Sub, SubAssign};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct RoughAltitude {
    pub value: i16,
}

impl RoughAltitude {
    pub const fn new(value: i16) -> Self {
        Self { value }
    }

    pub fn from_int(value: i32) -> Self {
        Self { value: value as i16 }
    }

    pub fn from_double(value: f64) -> Self {
        Self { value: iround(value) as i16 }
    }

    pub const fn max() -> Self {
        Self { value: i16::MAX }
    }

    pub fn set_short(&mut self, other: i16) {
        self.value = other;
    }

    pub fn set_int(&mut self, other: i32) {
        self.value = other as i16;
    }

    pub fn set_double(&mut self, other: f64) {
        self.value = iround(other) as i16;
    }

    pub const fn as_short(&self) -> i16 {
        self.value
    }

    pub const fn as_int(&self) -> i32 {
        self.value as i32
    }

    pub const fn as_double(&self) -> f64 {
        self.value as f64
    }

    pub const fn is_positive(&self) -> bool {
        self.value > 0
    }

    pub const fn is_negative(&self) -> bool {
        self.value < 0
    }
}

impl Add for RoughAltitude {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self::from_int(self.value as i32 + other.value as i32)
    }
}

impl Sub for RoughAltitude {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Self::from_int(self.value as i32 - other.value as i32)
    }
}

impl Mul<f64> for RoughAltitude {
    type Output = f64;
    fn mul(self, other: f64) -> f64 {
        self.value as f64 * other
    }
}

impl Mul<RoughAltitude> for f64 {
    type Output = f64;
    fn mul(self, other: RoughAltitude) -> f64 {
        other * self
    }
}

impl Div<f64> for RoughAltitude {
    type Output = f64;
    fn div(self, other: f64) -> f64 {
        self.value as f64 / other
    }
}

impl Div<RoughAltitude> for RoughAltitude {
    type Output = f64;
    fn div(self, other: RoughAltitude) -> f64 {
        self.value as f64 / other.value as f64
    }
}

impl AddAssign for RoughAltitude {
    fn add_assign(&mut self, other: Self) {
        *self = *self + other;
    }
}

impl SubAssign for RoughAltitude {
    fn sub_assign(&mut self, other: Self) {
        *self = *self - other;
    }
}
