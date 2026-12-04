// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use std::cmp::Ordering;
use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

pub const CELSIUS_OFFSET: f64 = 273.15;

pub const fn kelvin_to_celsius(kelvin: f64) -> f64 {
    kelvin - CELSIUS_OFFSET
}

pub const fn celsius_to_kelvin(celsius: f64) -> f64 {
    celsius + CELSIUS_OFFSET
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Temperature {
    pub value: f64,
}

impl Temperature {
    pub const fn from_native(value: f64) -> Self {
        Self { value }
    }

    pub const fn from_kelvin(value: f64) -> Self {
        Self::from_native(value)
    }

    pub const fn from_celsius(value: f64) -> Self {
        Self::from_kelvin(celsius_to_kelvin(value))
    }

    pub const fn to_native(&self) -> f64 {
        self.value
    }

    pub const fn to_kelvin(&self) -> f64 {
        self.to_native()
    }

    pub const fn to_celsius(&self) -> f64 {
        kelvin_to_celsius(self.to_kelvin())
    }

    pub fn absolute(&self) -> Self {
        Self::from_kelvin(self.value.abs())
    }

    pub fn from_user(value: f64) -> Self {
        crate::units::units::temperature_from_user(value)
    }

    pub fn to_user(&self) -> f64 {
        crate::units::units::temperature_to_user(*self)
    }
}

impl PartialOrd for Temperature {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.value.partial_cmp(&other.value)
    }
}

impl Neg for Temperature {
    type Output = Self;
    fn neg(self) -> Self {
        Self::from_native(-self.value)
    }
}

impl Sub for Temperature {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Self::from_native(self.value - other.value)
    }
}

impl SubAssign for Temperature {
    fn sub_assign(&mut self, other: Self) {
        self.value -= other.value;
    }
}

impl Add for Temperature {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self::from_native(self.value + other.value)
    }
}

impl AddAssign for Temperature {
    fn add_assign(&mut self, other: Self) {
        self.value += other.value;
    }
}

impl Mul<f64> for Temperature {
    type Output = Self;
    fn mul(self, other: f64) -> Self {
        Self::from_native(self.value * other)
    }
}

impl MulAssign<f64> for Temperature {
    fn mul_assign(&mut self, other: f64) {
        self.value *= other;
    }
}

impl Div<f64> for Temperature {
    type Output = Self;
    fn div(self, other: f64) -> Self {
        Self::from_native(self.value / other)
    }
}

impl DivAssign<f64> for Temperature {
    fn div_assign(&mut self, other: f64) {
        self.value /= other;
    }
}

