// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::time::TimeStamp;

pub struct ReplayClock {
    clock: TimeStamp,
    last_time: TimeStamp,
}

impl ReplayClock {
    pub fn new() -> Self {
        let mut result = Self {
            clock: TimeStamp::new(0.0),
            last_time: TimeStamp::undefined(),
        };
        result.reset();
        result
    }

    pub fn reset(&mut self) {
        self.clock = TimeStamp::new(0.0);
        self.last_time = TimeStamp::undefined();
    }

    pub fn next_clock(&mut self, time: TimeStamp) -> TimeStamp {
        let offset = if !time.is_defined()
            || !self.last_time.is_defined()
            || time < self.last_time
        {
            1.0
        } else if time > self.last_time {
            time - self.last_time
        } else {
            0.010
        };
        self.last_time = time;
        self.clock += offset;
        self.clock
    }
}

impl Default for ReplayClock {
    fn default() -> Self {
        Self::new()
    }
}
