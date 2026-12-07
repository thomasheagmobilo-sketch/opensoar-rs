// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Computer/ConditionMonitor/ConditionMonitorWind.{hpp,cpp}

use geo_core::SpeedVector;
use math_core::angle::Angle;
use nmea::info::NmeaInfo;

use super::{ConditionMonitor, MonitorTimes};
use crate::events::{Event, MSG_WIND};
use crate::settings::ComputerSettings;
use crate::state::DerivedInfo;

pub struct ConditionMonitorWind {
    pub times: MonitorTimes,
    pub wind: SpeedVector,
    pub last_wind: SpeedVector,
}

impl ConditionMonitorWind {
    pub fn new() -> Self {
        Self { times: MonitorTimes::new(5.0 * 60.0, 10.0), wind: SpeedVector::zero(), last_wind: SpeedVector::zero() }
    }
}

impl Default for ConditionMonitorWind {
    fn default() -> Self {
        Self::new()
    }
}

impl ConditionMonitor for ConditionMonitorWind {
    fn times(&mut self) -> &mut MonitorTimes {
        &mut self.times
    }

    fn check_condition(&mut self, _basic: &NmeaInfo, calculated: &DerivedInfo, _settings: &ComputerSettings) -> bool {
        self.wind = calculated.get_wind_or_zero();

        if !calculated.flight.flying {
            self.last_wind = self.wind;
            return false;
        }

        let mag_change = (self.wind.norm - self.last_wind.norm).abs();
        let dir_change = (self.wind.bearing - self.last_wind.bearing).as_delta().absolute();

        if mag_change > 2.5 {
            return true;
        }

        self.wind.norm > 5.0 && dir_change > Angle::degrees(45.0)
    }

    fn notify(&mut self, events: &mut Vec<Event>) {
        events.push(Event::Message(MSG_WIND));
    }

    fn save_last(&mut self) {
        self.last_wind = self.wind;
    }
}
