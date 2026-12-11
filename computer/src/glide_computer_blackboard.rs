// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Computer/GlideComputerBlackboard.{hpp,cpp}: die vom GlideComputer gehaltenen Daten
//! (GPS-Info, berechnete Info, Einstellungen, am Ziel gesicherter Zustand).


use crate::settings::ComputerSettings;
use crate::state::{DerivedInfo, MoreData};

pub struct GlideComputerBlackboard {
    pub gps_info: MoreData,
    pub calculated_info: DerivedInfo,
    pub computer_settings: ComputerSettings,
    /// `Finish_Derived_Info`: am Ziel gesicherte Berechnung
    pub finish_derived_info: DerivedInfo,
}

impl GlideComputerBlackboard {
    pub fn new() -> Self {
        Self {
            gps_info: MoreData::zeroed(),
            calculated_info: DerivedInfo::zeroed(),
            computer_settings: ComputerSettings::zeroed(),
            finish_derived_info: DerivedInfo::zeroed(),
        }
    }

    /// Resets the GlideComputerBlackboard
    pub fn reset_flight(&mut self, _full: bool) {
        self.gps_info.reset();
        self.calculated_info.reset();
    }

    /// Starts the task on the GlideComputerBlackboard
    pub fn start_task(&mut self) {
        self.calculated_info.circling_info.cruise_start_location = self.gps_info.location;
        self.calculated_info.circling_info.cruise_start_altitude = self.gps_info.nav_altitude;
        self.calculated_info.circling_info.cruise_start_time = self.gps_info.time;

        // JMW reset time cruising/time circling stats on task start
        self.calculated_info.circling_info.time_circling = 0.0;
        self.calculated_info.circling_info.time_cruise = 0.0;
        self.calculated_info.circling_info.time_climb_noncircling = 0.0;
        self.calculated_info.circling_info.time_climb_circling = 0.0;
        self.calculated_info.circling_info.total_height_gain = 0.0;

        // reset max height gain stuff on task start
        self.calculated_info.circling_info.max_height_gain = 0.0;
    }

    pub fn save_finish(&mut self) {
        // JMW save calculated data at finish
        self.finish_derived_info = self.calculated_info.clone();
    }

    pub fn restore_finish(&mut self) {
        let flight = self.calculated_info.flight;
        self.calculated_info = self.finish_derived_info.clone();
        /* retain some of the data to avoid confusing some of our subsystems
        (e.g. spurious takeoff/landing detection) */
        self.calculated_info.flight = flight;
    }

    /// Retrieves GPS data from the DeviceBlackboard
    pub fn read_blackboard(&mut self, nmea_info: &MoreData) {
        self.gps_info = nmea_info.clone();
    }

    /// Retrieves settings from the DeviceBlackboard
    pub fn read_computer_settings(&mut self, settings: &ComputerSettings) {
        self.computer_settings = settings.clone();
    }
}

impl Default for GlideComputerBlackboard {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests_k15 {
    use super::*;

    #[test]
    fn default_ist_new() {
        let b = GlideComputerBlackboard::default();
        assert!(!b.calculated_info.flight.flying);
        assert!(!b.finish_derived_info.ordered_task_stats.task_finished);
    }

    #[test]
    fn restore_finish_behaelt_flugzustand() {
        let mut b = GlideComputerBlackboard::new();
        b.calculated_info.ordered_task_stats.task_finished = true;
        b.calculated_info.circling_info.time_circling = 42.0;
        b.save_finish();
        // danach geaendert: Landung, Kreiszeit zurueckgesetzt
        b.calculated_info.circling_info.time_circling = 0.0;
        b.calculated_info.ordered_task_stats.task_finished = false;
        b.calculated_info.flight.flying = false;
        b.finish_derived_info.flight.flying = true;
        b.restore_finish();
        // Daten vom Ziel zurueck, aber flight bleibt wie vor dem Aufruf (keine Schein-Landung/-Start)
        assert!(b.calculated_info.ordered_task_stats.task_finished);
        assert_eq!(b.calculated_info.circling_info.time_circling, 42.0);
        assert!(!b.calculated_info.flight.flying);
    }
}
