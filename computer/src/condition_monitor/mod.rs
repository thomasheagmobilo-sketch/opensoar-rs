// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Computer/ConditionMonitor/*: ConditionMonitor (Basis), Wind, FinalGlide, Sunset, AATTime,
//! GlideTerrain, LandableReachable, AirspaceEnterMonitor, ConditionMonitors, MoreConditionMonitors.

use basis_core::TimeStamp;
use nmea::info::NmeaInfo;

use crate::events::Event;
use crate::settings::ComputerSettings;
use crate::state::DerivedInfo;

pub mod aat_time;
pub mod airspace_enter;
pub mod final_glide;
pub mod glide_terrain;
pub mod landable_reachable;
pub mod sunset;
pub mod wind;

/// ConditionMonitor.hpp: gemeinsamer Zustand (Zeitpunkte, Intervalle).
#[derive(Clone, Copy, Debug)]
pub struct MonitorTimes {
    pub last_time_notification: TimeStamp,
    pub last_time_check: TimeStamp,
    pub interval_notification: f64,
    pub interval_check: f64,
}

impl MonitorTimes {
    pub const fn new(interval_notification: f64, interval_check: f64) -> Self {
        Self {
            last_time_notification: TimeStamp::undefined(),
            last_time_check: TimeStamp::undefined(),
            interval_notification,
            interval_check,
        }
    }

    /// ConditionMonitor::Ready_Time_Notification
    fn ready_time_notification(&self, t: TimeStamp) -> bool {
        if !t.is_defined() {
            return false;
        }
        if !self.last_time_notification.is_defined() || t < self.last_time_notification {
            return true;
        }
        if t >= self.last_time_notification + self.interval_notification {
            return true;
        }
        false
    }

    /// ConditionMonitor::Ready_Time_Check
    fn ready_time_check(&mut self, t: TimeStamp, restart: &mut bool) -> bool {
        if !t.is_defined() {
            return false;
        }
        if !self.last_time_check.is_defined() || t < self.last_time_check {
            self.last_time_notification = TimeStamp::undefined();
            *restart = true;
            return true;
        }
        if t >= self.last_time_check + self.interval_check {
            return true;
        }
        false
    }
}

/// Virtuelle Methoden des C++-ConditionMonitor.
pub trait ConditionMonitor {
    fn times(&mut self) -> &mut MonitorTimes;
    fn check_condition(&mut self, basic: &NmeaInfo, calculated: &DerivedInfo, settings: &ComputerSettings) -> bool;
    fn notify(&mut self, events: &mut Vec<Event>);
    fn save_last(&mut self);

    /// ConditionMonitor::Update
    fn update(
        &mut self,
        basic: &NmeaInfo,
        calculated: &DerivedInfo,
        settings: &ComputerSettings,
        events: &mut Vec<Event>,
    ) {
        if !calculated.flight.flying {
            return;
        }

        let mut restart = false;
        let time = basic.time;

        if self.times().ready_time_check(time, &mut restart) {
            self.times().last_time_check = time;

            #[allow(clippy::collapsible_if)] // Struktur des Originals beibehalten
            if self.check_condition(basic, calculated, settings) {
                if self.times().ready_time_notification(time) && !restart {
                    self.times().last_time_notification = time;
                    self.notify(events);
                    self.save_last();
                }
            }

            if restart {
                self.save_last();
            }
        }
    }
}

/// ConditionMonitors.{hpp,cpp}
pub struct ConditionMonitors {
    pub wind: wind::ConditionMonitorWind,
    pub finalglide: final_glide::ConditionMonitorFinalGlide,
    pub sunset: sunset::ConditionMonitorSunset,
    pub aattime: aat_time::ConditionMonitorAatTime,
    pub glideterrain: glide_terrain::ConditionMonitorGlideTerrain,
    pub landablereachable: landable_reachable::ConditionMonitorLandableReachable,
}

impl ConditionMonitors {
    pub fn new() -> Self {
        Self {
            wind: Default::default(),
            finalglide: Default::default(),
            sunset: Default::default(),
            aattime: Default::default(),
            glideterrain: Default::default(),
            landablereachable: Default::default(),
        }
    }

    pub fn update(
        &mut self,
        basic: &NmeaInfo,
        calculated: &DerivedInfo,
        settings: &ComputerSettings,
        events: &mut Vec<Event>,
    ) {
        self.wind.update(basic, calculated, settings, events);
        self.finalglide.update(basic, calculated, settings, events);
        self.sunset.update(basic, calculated, settings, events);
        self.aattime.update(basic, calculated, settings, events);
        self.glideterrain.update(basic, calculated, settings, events);
        self.landablereachable.update(basic, calculated, settings, events);
    }
}

impl Default for ConditionMonitors {
    fn default() -> Self {
        Self::new()
    }
}
