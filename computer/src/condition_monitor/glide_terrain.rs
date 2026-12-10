// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Computer/ConditionMonitor/ConditionMonitorGlideTerrain.{hpp,cpp}

use nmea::info::NmeaInfo;

use super::{ConditionMonitor, MonitorTimes};
use crate::events::{Event, Gce};
use crate::settings::ComputerSettings;
use crate::state::DerivedInfo;

pub struct ConditionMonitorGlideTerrain {
    pub times: MonitorTimes,
}

impl ConditionMonitorGlideTerrain {
    pub fn new() -> Self {
        Self { times: MonitorTimes::new(5.0 * 60.0, 1.0) }
    }
}

impl Default for ConditionMonitorGlideTerrain {
    fn default() -> Self {
        Self::new()
    }
}

impl ConditionMonitor for ConditionMonitorGlideTerrain {
    fn times(&mut self) -> &mut MonitorTimes {
        &mut self.times
    }

    fn check_condition(&mut self, _basic: &NmeaInfo, calculated: &DerivedInfo, _settings: &ComputerSettings) -> bool {
        if !calculated.flight.flying || !calculated.task_stats.task_valid {
            return false;
        }

        let res = &calculated.task_stats.total.solution_remaining;
        if !res.is_final_glide() {
            // only give message about terrain warnings if above final glide
            return false;
        }

        calculated.terrain.terrain_warning_location.is_valid()
    }

    fn notify(&mut self, events: &mut Vec<Event>) {
        events.push(Event::Gce(Gce::FlightmodeFinalglideTerrain));
    }

    fn save_last(&mut self) {}
}
