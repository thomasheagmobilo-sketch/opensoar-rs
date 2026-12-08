// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Computer/ConditionMonitor/ConditionMonitorSunset.{hpp,cpp}

use math_core::sun_ephemeris as sun;
use nmea::info::NmeaInfo;

use super::{ConditionMonitor, MonitorTimes};
use crate::events::{Event, MSG_SUNSET};
use crate::settings::ComputerSettings;
use crate::state::DerivedInfo;

pub struct ConditionMonitorSunset {
    pub times: MonitorTimes,
}

impl ConditionMonitorSunset {
    pub fn new() -> Self {
        Self { times: MonitorTimes::new(30.0 * 60.0, 60.0) }
    }
}

impl Default for ConditionMonitorSunset {
    fn default() -> Self {
        Self::new()
    }
}

impl ConditionMonitor for ConditionMonitorSunset {
    fn times(&mut self) -> &mut MonitorTimes {
        &mut self.times
    }

    fn check_condition(&mut self, basic: &NmeaInfo, calculated: &DerivedInfo, settings: &ComputerSettings) -> bool {
        if !basic.location_available.is_valid()
            || !basic.time_available.is_valid()
            || !basic.date_time_utc.is_date_plausible()
            || !calculated.flight.flying
            || !basic.gps.real
            || !calculated.task_stats.task_valid
        {
            return false;
        }

        let res = &calculated.task_stats.total.solution_remaining;
        if !res.is_ok() {
            return false;
        }

        // @todo should be destination location
        let dt = &basic.date_time_utc;
        let result = sun::calc_sun_times(
            sun::GeoPoint::new(basic.location.longitude, basic.location.latitude),
            sun::BrokenDateTime::new(dt.date.year, dt.date.month, dt.date.day, dt.time.hour, dt.time.minute, dt.time.second),
            sun::RoughTimeDelta::from_minutes(settings.utc_offset.as_minutes() as i16),
        );

        // time_local + utc_offset.ToDuration(): Sekunden (minutes -> duration<double>)
        let time_local = basic.time + f64::from(settings.utc_offset.as_minutes()) * 60.0;
        // Cast<Hours>: Sekunden / 3600
        let d1 = (time_local + res.time_elapsed).value / 3600.0;
        let d0 = time_local.value / 3600.0;

        (d1 > result.time_of_sunset) && (d0 < result.time_of_sunset)
    }

    fn notify(&mut self, events: &mut Vec<Event>) {
        events.push(Event::Message(MSG_SUNSET));
    }

    fn save_last(&mut self) {}
}
