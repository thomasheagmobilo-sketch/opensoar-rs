// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RoughSpeed {
    pub value: u16,
}

impl RoughSpeed {
    pub fn new(value: f64) -> Self {
        Self {
            value: (value * 512.0) as u16,
        }
    }

    pub const fn from_raw(value: u16) -> Self {
        Self { value }
    }

    pub fn set(&mut self, other: f64) {
        self.value = (other * 512.0) as u16;
    }

    pub const fn as_double(&self) -> f64 {
        self.value as f64 / 512.0
    }
}
