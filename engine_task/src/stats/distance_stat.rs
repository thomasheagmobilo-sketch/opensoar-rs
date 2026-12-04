// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DistanceStat {
    pub distance: f64,
    pub speed: f64,
    pub speed_incremental: f64,
}

impl DistanceStat {
    pub const fn reset(&mut self) {
        self.distance = -1.0;
        self.speed = 0.0;
        self.speed_incremental = 0.0;
    }

    pub const fn is_defined(&self) -> bool {
        self.distance >= 0.0
    }

    pub const fn set_distance(&mut self, d: f64) {
        self.distance = d;
    }

    pub const fn get_distance(&self) -> f64 {
        self.distance
    }

    pub const fn get_speed(&self) -> f64 {
        self.speed
    }

    pub const fn get_speed_incremental(&self) -> f64 {
        self.speed_incremental
    }






}

impl Default for DistanceStat {
    fn default() -> Self {
        Self {
            distance: -1.0,
            speed: 0.0,
            speed_incremental: 0.0,
        }
    }
}
