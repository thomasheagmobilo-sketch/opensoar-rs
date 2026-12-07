// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Computer/ConditionMonitor/ConditionMonitorLandableReachable.{hpp,cpp}

use nmea::info::NmeaInfo;

use super::{ConditionMonitor, MonitorTimes};
use crate::events::{Event, Gce};
use crate::settings::ComputerSettings;
use crate::state::DerivedInfo;

pub struct ConditionMonitorLandableReachable {
    pub times: MonitorTimes,
    pub last_reachable: bool,
    pub now_reachable: bool,
}

impl ConditionMonitorLandableReachable {
    pub fn new() -> Self {
        Self { times: MonitorTimes::new(5.0 * 60.0, 1.0), last_reachable: false, now_reachable: false }
    }
}

impl Default for ConditionMonitorLandableReachable {
    fn default() -> Self {
        Self::new()
    }
}

impl ConditionMonitor for ConditionMonitorLandableReachable {
    fn times(&mut self) -> &mut MonitorTimes {
        &mut self.times
    }

    fn check_condition(&mut self, _basic: &NmeaInfo, calculated: &DerivedInfo, _settings: &ComputerSettings) -> bool {
        if !calculated.flight.flying {
            return false;
        }

        self.now_reachable = calculated.common_stats.landable_reachable;

        // warn when becoming unreachable
        !self.now_reachable && self.last_reachable
    }

    fn notify(&mut self, events: &mut Vec<Event>) {
        events.push(Event::Gce(Gce::LandableUnreachable));
    }

    fn save_last(&mut self) {
        self.last_reachable = self.now_reachable;
    }
}
