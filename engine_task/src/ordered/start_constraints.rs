// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::task_behaviour::TaskStartMargins;
use basis_core::RoughTimeSpan;
use engine_glide::AircraftState;
use geo_core::AltitudeReference;

#[derive(Clone, Debug)]
pub struct StartConstraints {
    pub open_time_span: RoughTimeSpan,
    pub max_speed: f64,
    pub max_height: u32,
    pub max_height_ref: AltitudeReference,
    pub require_arm: bool,
    pub score_exit: bool,
    pub fai_finish: bool,
    pub pev_start_wait_time: f64,
    pub pev_start_window: f64,
    pub pev_start: i64,
    pub pev_open: i64,
    pub pev_closed: i64,
}

impl StartConstraints {
    pub fn default_values() -> Self {
        Self {
            open_time_span: RoughTimeSpan::invalid(),
            max_speed: 0.0,
            max_height: 0,
            max_height_ref: AltitudeReference::AGL,
            require_arm: false,
            score_exit: true,
            fai_finish: false,
            pev_start_wait_time: 0.0,
            pev_start_window: 0.0,
            pev_start: 0,
            pev_open: 0,
            pev_closed: 0,
        }
    }

    pub fn set_defaults(&mut self) {
        *self = Self::default_values();
    }

    pub fn check_speed(&self, ground_speed: f64, margins: Option<&TaskStartMargins>) -> bool {
        if self.max_speed == 0.0 || self.fai_finish {
            return true;
        }
        let margin = margins.map_or(0.0, |m| m.max_speed_margin);
        ground_speed <= self.max_speed + margin
    }

    pub fn check_height(
        &self,
        state: &AircraftState,
        start_elevation: f64,
        margins: Option<&TaskStartMargins>,
    ) -> bool {
        if self.max_height == 0 || self.fai_finish {
            return true;
        }
        let margin = margins.map_or(0u32, |m| m.max_height_margin);
        // StartConstraints.cpp:59/61: max_height + margin ist unsigned und
        // laeuft bei Ueberlauf um, bevor nach double gewandelt wird.
        let limit = self.max_height.wrapping_add(margin) as f64;
        if self.max_height_ref == AltitudeReference::MSL {
            state.altitude <= limit
        } else {
            state.altitude <= limit + start_elevation
        }
    }
}
