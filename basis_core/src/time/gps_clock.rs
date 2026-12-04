// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::time::TimeStamp;

const RESET_VALUE: TimeStamp = TimeStamp { value: -99999.0 };

pub struct GpsClock {
    last: TimeStamp,
}

impl GpsClock {
    pub fn new() -> Self {
        Self { last: RESET_VALUE }
    }

    pub fn reset(&mut self) {
        self.last = RESET_VALUE;
    }

    pub fn update(&mut self, now: TimeStamp) {
        self.last = now;
    }

    pub fn check_reverse(&mut self, now: TimeStamp) -> bool {
        if now < self.last {
            self.update(now);
            true
        } else {
            false
        }
    }

    pub fn check_advance(&mut self, now: TimeStamp, dt: f64) -> bool {
        if self.check_reverse(now) {
            return false;
        }
        if now.value >= self.last.value + dt {
            self.update(now);
            true
        } else {
            false
        }
    }
}

impl Default for GpsClock {
    fn default() -> Self {
        Self::new()
    }
}
