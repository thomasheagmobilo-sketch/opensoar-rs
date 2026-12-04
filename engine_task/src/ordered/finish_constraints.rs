// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use engine_glide::AircraftState;
use geo_core::AltitudeReference;

#[derive(Clone, Copy, Debug)]
pub struct FinishConstraints {
    pub min_height: u32,
    pub min_height_ref: AltitudeReference,
    pub fai_finish: bool,
}

impl FinishConstraints {
    pub const fn default_values() -> Self {
        Self {
            min_height: 0,
            min_height_ref: AltitudeReference::AGL,
            fai_finish: false,
        }
    }

    pub fn set_defaults(&mut self) {
        *self = Self::default_values();
    }

    pub fn check_height(&self, state: &AircraftState, finish_elevation: f64) -> bool {
        if self.min_height == 0 {
            return true;
        }
        if self.min_height_ref == AltitudeReference::MSL {
            state.altitude >= self.min_height as f64
        } else {
            state.altitude >= self.min_height as f64 + finish_elevation
        }
    }
}
