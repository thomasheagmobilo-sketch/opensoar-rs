// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Computer/ConditionMonitor/ConditionMonitorFinalGlide.{hpp,cpp}

use nmea::info::NmeaInfo;

use super::{ConditionMonitor, MonitorTimes};
use crate::events::{Event, Gce};
use crate::settings::ComputerSettings;
use crate::state::DerivedInfo;

pub struct ConditionMonitorFinalGlide {
    pub times: MonitorTimes,
    pub tad: f64,
    pub last_tad: f64,
}

impl ConditionMonitorFinalGlide {
    pub fn new() -> Self {
        Self { times: MonitorTimes::new(5.0 * 60.0, 1.0), tad: 0.0, last_tad: 0.0 }
    }
}

impl Default for ConditionMonitorFinalGlide {
    fn default() -> Self {
        Self::new()
    }
}

impl ConditionMonitor for ConditionMonitorFinalGlide {
    fn times(&mut self) -> &mut MonitorTimes {
        &mut self.times
    }

    fn check_condition(&mut self, _basic: &NmeaInfo, calculated: &DerivedInfo, _settings: &ComputerSettings) -> bool {
        if !calculated.flight.flying || !calculated.task_stats.task_valid {
            return false;
        }

        let res = &calculated.task_stats.total.solution_remaining;

        // TODO: use low pass filter
        self.tad = res.altitude_difference * 0.2 + 0.8 * self.tad;

        let before_final_glide = !res.is_final_glide();

        if before_final_glide {
            self.times.interval_notification = 5.0 * 60.0;

            if self.tad > 50.0 && self.last_tad < -50.0 {
                // report above final glide early
                return true;
            } else if self.tad < -50.0 {
                self.last_tad = self.tad;
            }
        } else {
            self.times.interval_notification = 60.0;

            if res.is_final_glide() {
                if self.last_tad < -50.0 && self.tad > 1.0 {
                    // just reached final glide, previously well below
                    return true;
                }

                if self.last_tad > 1.0 && self.tad < -50.0 {
                    // dropped well below final glide, previously above
                    self.last_tad = self.tad;
                    return true; // JMW this was true before
                }
            }
        }

        false
    }

    fn notify(&mut self, events: &mut Vec<Event>) {
        if self.tad > 1.0 {
            events.push(Event::Gce(Gce::FlightmodeFinalglideAbove));
        }
        if self.tad < -1.0 {
            events.push(Event::Gce(Gce::FlightmodeFinalglideBelow));
        }
    }

    fn save_last(&mut self) {
        self.last_tad = self.tad;
    }
}
