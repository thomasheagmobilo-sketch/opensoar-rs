// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use basis_core::TimeStamp;
use engine_glide::AircraftState;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StartStats {
    pub time: TimeStamp,
    pub altitude: f64,
    pub ground_speed: f64,
}

impl StartStats {
    pub fn reset(&mut self) {
        self.time = TimeStamp::undefined();
    }

    pub const fn has_started(&self) -> bool {
        self.time.is_defined()
    }

    pub fn set_started(&mut self, aircraft: &AircraftState) {
        self.time = aircraft.time;
        self.altitude = aircraft.altitude;
        self.ground_speed = aircraft.ground_speed;
    }

    pub const fn get_started_time(&self) -> TimeStamp {
        self.time
    }




}

impl Default for StartStats {
    fn default() -> Self {
        Self {
            time: TimeStamp::undefined(),
            altitude: 0.0,
            ground_speed: 0.0,
        }
    }
}
