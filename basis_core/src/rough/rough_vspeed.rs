// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RoughVSpeed {
    pub value: i16,
}

impl RoughVSpeed {
    pub fn new(value: f64) -> Self {
        Self {
            value: (value * 256.0) as i16,
        }
    }

    pub const fn from_raw(value: i16) -> Self {
        Self { value }
    }

    pub fn set(&mut self, other: f64) {
        self.value = (other * 256.0) as i16;
    }

    pub const fn as_double(&self) -> f64 {
        self.value as f64 / 256.0
    }
}
