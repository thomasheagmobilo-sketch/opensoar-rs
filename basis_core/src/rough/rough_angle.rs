// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use math_core::Angle;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoughAngle {
    pub value: i16,
}

impl RoughAngle {
    pub fn new(value: Angle) -> Self {
        Self {
            value: (value.radians_value() * 4096.0) as i16,
        }
    }

    pub fn from_raw(value: i16) -> Self {
        Self { value }
    }

    pub fn set(&mut self, other: Angle) {
        self.value = (other.radians_value() * 4096.0) as i16;
    }

    pub fn to_angle(&self) -> Angle {
        Angle::radians(self.value as f64 / 4096.0)
    }
}

impl std::ops::Sub for RoughAngle {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Self::from_raw(self.value.wrapping_sub(other.value))
    }
}
