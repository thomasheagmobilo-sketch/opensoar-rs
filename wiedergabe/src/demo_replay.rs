// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! `Replay/DemoReplay.cpp/.hpp`

use crate::aircraft_sim::AircraftSim;
use crate::task_accessor::TaskAccessor;
use crate::task_auto_pilot::{AutopilotParameters, TaskAutoPilot};
use engine_glide::FloatDuration;
use geo_core::GeoPoint;

#[derive(Default)]
pub struct DemoReplay {
    pub parms: AutopilotParameters,
    pub autopilot: TaskAutoPilot,
    pub aircraft: AircraftSim,
}

impl DemoReplay {
    pub fn start(&mut self, task: &TaskAccessor, default_location: &GeoPoint) {
        self.autopilot.set_default_location(default_location);
        self.autopilot.start(&self.parms, task);
        self.aircraft
            .start(&self.autopilot.location_start, &self.autopilot.location_previous, self.parms.start_alt);
    }

    pub fn update(&mut self, time_scale: FloatDuration, task: &mut TaskAccessor) -> bool {
        self.autopilot.update_state(&self.parms, task, self.aircraft.get_state_mut(), time_scale);
        self.aircraft.update(self.autopilot.heading, time_scale);
        self.autopilot.update_autopilot(&self.parms, task, self.aircraft.get_state())
    }
}
