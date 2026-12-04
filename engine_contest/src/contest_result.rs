// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! ContestResult.hpp

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct ContestResult {
    pub score: f64,
    pub distance: f64,
    /// FloatDuration: Sekunden als double
    pub time: f64,
}

impl ContestResult {
    pub fn reset(&mut self) {
        self.score = 0.0;
        self.distance = 0.0;
        self.time = 0.0;
    }

    pub fn is_defined(&self) -> bool {
        self.score > 0.0
    }

    pub fn get_speed(&self) -> f64 {
        if self.time > 0.0 { self.distance / self.time } else { 0.0 }
    }
}
