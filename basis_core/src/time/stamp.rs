// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use std::ops::{Add, AddAssign, Sub};

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct TimeStamp {
    pub value: f64,
}

impl TimeStamp {
    pub const fn new(value: f64) -> Self {
        Self { value }
    }

    pub const fn undefined() -> Self {
        Self { value: -1.0 }
    }

    pub const fn is_defined(&self) -> bool {
        self.value >= 0.0
    }

    pub const fn to_duration(&self) -> f64 {
        self.value
    }

    pub fn cast_minutes(&self) -> i64 {
        (self.value / 60.0) as i64
    }

    pub fn cast_seconds(&self) -> i64 {
        self.value as i64
    }
}

impl Add<f64> for TimeStamp {
    type Output = Self;
    fn add(self, delta: f64) -> Self {
        Self::new(self.value + delta)
    }
}

impl Sub<f64> for TimeStamp {
    type Output = Self;
    fn sub(self, delta: f64) -> Self {
        Self::new(self.value - delta)
    }
}

impl Sub<TimeStamp> for TimeStamp {
    type Output = f64;
    fn sub(self, other: TimeStamp) -> f64 {
        self.value - other.value
    }
}

impl AddAssign<f64> for TimeStamp {
    fn add_assign(&mut self, delta: f64) {
        self.value += delta;
    }
}

pub fn fdim(a: TimeStamp, b: TimeStamp) -> f64 {
    let (x, y) = (a.value, b.value);
    if x > y { x - y } else if x <= y { 0.0 } else { f64::NAN } // std::fdim
}
