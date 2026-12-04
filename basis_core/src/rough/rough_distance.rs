// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RoughDistance {
    pub value: u32,
}

impl RoughDistance {
    pub fn new(value: f64) -> Self {
        Self { value: value as u32 }
    }

    pub const fn from_raw(value: u32) -> Self {
        Self { value }
    }

    pub fn set(&mut self, other: f64) {
        self.value = other as u32;
    }

    pub const fn as_double(&self) -> f64 {
        self.value as f64
    }

    pub const fn is_zero(&self) -> bool {
        self.value == 0
    }
}

impl PartialOrd for RoughDistance {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.value.cmp(&other.value))
    }
}
