// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::time::TimeStamp;

pub struct DeltaTime {
    last_time: TimeStamp,
}

impl DeltaTime {
    pub fn new() -> Self {
        let mut result = Self {
            last_time: TimeStamp::new(0.0),
        };
        result.reset();
        result
    }

    /// Lesezugriff auf den letzten Zeitstempel (Differenztest k12).
    pub fn last_time(&self) -> TimeStamp {
        self.last_time
    }

    pub fn reset(&mut self) {
        self.last_time = TimeStamp::undefined();
    }

    pub fn is_defined(&self) -> bool {
        self.last_time.is_defined()
    }

    pub fn update(
        &mut self,
        current_time: TimeStamp,
        min_delta: f64,
        warp_tolerance: f64,
    ) -> f64 {
        assert!(current_time.is_defined());
        assert!(min_delta >= 0.0);
        assert!(warp_tolerance >= 0.0);

        if !self.is_defined() {
            self.last_time = current_time;
            return 0.0;
        }

        if current_time < self.last_time {
            let delta = self.last_time - current_time;
            self.last_time = current_time;
            return if delta < warp_tolerance { 0.0 } else { -1.0 };
        }

        let delta = current_time - self.last_time;
        if delta < min_delta {
            return 0.0;
        }

        self.last_time = current_time;
        if delta > 4.0 * 3600.0 {
            -1.0
        } else {
            delta
        }
    }
}

impl Default for DeltaTime {
    fn default() -> Self {
        Self::new()
    }
}
