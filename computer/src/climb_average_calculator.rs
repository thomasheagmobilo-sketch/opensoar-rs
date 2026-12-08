// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Computer/ClimbAverageCalculator.cpp/.hpp

use basis_core::TimeStamp;

const MAX_HISTORY: usize = 40;

#[derive(Clone, Copy, Debug)]
pub struct HistoryItem {
    pub time: TimeStamp,
    pub altitude: f64,
}

impl HistoryItem {
    fn is_defined(&self) -> bool {
        self.time.is_defined()
    }
}

pub struct ClimbAverageCalculator {
    pub history: [HistoryItem; MAX_HISTORY],
    pub newest_val_index: i32,
}

impl ClimbAverageCalculator {
    /// Wie C++ nach memset(0): Zeitstempel 0 (definiert), newestValIndex 0.
    pub fn zeroed() -> Self {
        Self {
            history: [HistoryItem { time: TimeStamp::new(0.0), altitude: 0.0 }; MAX_HISTORY],
            newest_val_index: 0,
        }
    }

    pub fn reset(&mut self) {
        self.newest_val_index = -1;
        for h in self.history.iter_mut() {
            h.time = TimeStamp::undefined();
        }
    }

    pub fn get_average(&mut self, time: TimeStamp, altitude: f64, average_time: f64) -> f64 {
        // Nur weiterschalten, wenn die Zeit voranschreitet
        if self.newest_val_index < 0
            || !self.history[self.newest_val_index as usize].is_defined()
            || time > self.history[self.newest_val_index as usize].time
        {
            self.newest_val_index = if self.newest_val_index < MAX_HISTORY as i32 - 1 {
                self.newest_val_index + 1
            } else {
                0
            };
        }

        let newest = self.newest_val_index as usize;
        self.history[newest] = HistoryItem { time, altitude };

        let mut best_history = newest;
        for i in 0..MAX_HISTORY {
            if !self.history[i].is_defined() {
                continue;
            }
            if self.history[i].time + average_time < time {
                continue;
            }
            if self.history[i].time < self.history[best_history].time {
                best_history = i;
            }
        }

        if best_history != newest {
            return (altitude - self.history[best_history].altitude)
                / (time - self.history[best_history].time);
        }
        0.0
    }

    pub fn expired(&self, now: TimeStamp, max_age: f64) -> bool {
        if self.newest_val_index < 0 {
            return true;
        }
        let item = self.history[self.newest_val_index as usize];
        if !item.is_defined() {
            return true;
        }
        now < item.time || now > item.time + max_age
    }
}
