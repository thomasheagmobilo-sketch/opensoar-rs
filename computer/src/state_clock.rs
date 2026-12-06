// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Computer/StateClock.hpp (Release-Asserts wie auf Android entfallen)

/// `StateClock<max_value, max_delta>`
#[derive(Clone, Copy, Debug)]
pub struct StateClock<const MAX_VALUE: u32, const MAX_DELTA: u32> {
    pub value: f64,
}

impl<const MAX_VALUE: u32, const MAX_DELTA: u32> StateClock<MAX_VALUE, MAX_DELTA> {
    /// memset(0)
    pub const fn zeroed() -> Self {
        Self { value: 0.0 }
    }

    pub fn clear(&mut self) {
        self.value = 0.0;
    }

    pub fn is_defined(&self) -> bool {
        self.value > 0.0
    }

    /// std::min(delta, FloatDuration{max_delta}) = (b < a) ? b : a
    fn limit_delta(delta: f64) -> f64 {
        let m = MAX_DELTA as f64;
        if m < delta {
            m
        } else {
            delta
        }
    }

    pub fn add(&mut self, delta: f64) {
        self.value += Self::limit_delta(delta);
        if self.value > MAX_VALUE as f64 {
            self.value = MAX_VALUE as f64;
        }
    }

    pub fn subtract(&mut self, delta: f64) {
        self.value -= Self::limit_delta(delta);
        if self.value < 0.0 {
            self.value = 0.0;
        }
    }

    pub fn ge(&self, other: f64) -> bool {
        self.value >= other
    }
}
