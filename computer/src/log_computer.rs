// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Computer/LogComputer.{hpp,cpp}. Logger-Aufrufe (LogStartEvent/LogPoint) werden als
//! Ereignisse aufgezeichnet; Logger-I/O-Fehler (try/catch) entfallen ohne Logger.

use basis_core::time::gps_clock::GpsClock;
use fluglogger::settings::LoggerSettings;
use geo_core::GeoPoint;
use nmea::info::NmeaInfo;

use crate::events::Event;
use crate::state::{DerivedInfo, MoreData};

pub struct LogComputer {
    pub last_location: GeoPoint,
    log_clock: GpsClock,
    pub fast_log_num: u32,
    /// Logger *logger != nullptr (SetLogger)
    has_logger: bool,
}

impl LogComputer {
    pub fn new() -> Self {
        Self { last_location: GeoPoint::invalid(), log_clock: GpsClock::new(), fast_log_num: 0, has_logger: false }
    }

    pub fn set_logger(&mut self) {
        debug_assert!(!self.has_logger);
        self.has_logger = true;
    }

    pub fn reset(&mut self) {
        self.last_location = GeoPoint::invalid();
        self.fast_log_num = 0;
    }

    pub fn start_task(&mut self, _basic: &NmeaInfo, events: &mut Vec<Event>) {
        if self.has_logger {
            events.push(Event::LogStart);
        }
    }

    pub fn run(
        &mut self,
        basic: &MoreData,
        calculated: &DerivedInfo,
        settings_logger: &LoggerSettings,
        events: &mut Vec<Event>,
    ) -> bool {
        let location_jump = basic.location_available.is_valid()
            && self.last_location.is_valid()
            && basic.location.distance_s(&self.last_location) > 200.0;

        self.last_location = basic.get_location_or_invalid();

        if location_jump {
            // prevent bad fixes from being logged
            return false;
        }

        // log points more often in circling mode
        let period: f64;
        if self.fast_log_num != 0 {
            period = 1.0;
            self.fast_log_num -= 1;
        } else {
            period = if calculated.circling_info.circling {
                f64::from(settings_logger.time_step_circling)
            } else {
                f64::from(settings_logger.time_step_cruise)
            };
        }

        if self.log_clock.check_advance(basic.time, period) && self.has_logger {
            events.push(Event::LogPoint);
        }

        true
    }

    pub fn set_fast_logging(&mut self) {
        self.fast_log_num = 5;
    }
}

impl Default for LogComputer {
    fn default() -> Self {
        Self::new()
    }
}
