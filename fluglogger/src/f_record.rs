// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Logger/LoggerFRecord.hpp + LoggerFRecord.cpp (F-Record: Satellitenkonstellation).

use basis_core::TimeStamp;
use basis_core::time::gps_clock::GpsClock;
use nmea::gps_state::{GpsState, MAXSATELLITES};

/// 4,5 Minuten
pub const DEFAULT_UPDATE_TIME: f64 = 270.0;
pub const ACCELERATED_UPDATE_TIME: f64 = 30.0;

pub struct LoggerFRecord {
    clock: GpsClock,
    satellite_ids_available: bool,
    satellite_ids: [i32; MAXSATELLITES],
}

impl LoggerFRecord {
    /// Im Original bleiben die Felder bis zum ersten `Reset()` unbelegt (Nullen, wie
    /// `-ftrivial-auto-var-init=zero`); `Reset()` wird vor der ersten Benutzung gerufen.
    pub fn new() -> Self {
        Self { clock: GpsClock::new(), satellite_ids_available: false, satellite_ids: [0; MAXSATELLITES] }
    }

    pub fn reset(&mut self) {
        self.satellite_ids_available = false;
        self.clock.reset();
    }

    fn is_bad_signal(gps: &GpsState) -> bool {
        !gps.satellites_used_available.is_valid() || gps.satellites_used < 3
    }

    fn check_satellites_changed(&self, gps: &GpsState) -> bool {
        gps.satellite_ids_available.is_valid() != self.satellite_ids_available
            || (self.satellite_ids_available && gps.satellite_ids != self.satellite_ids)
    }

    /// `true`, wenn der IGCWriter einen neuen F-Record schreiben soll.
    pub fn update(&mut self, gps: &GpsState, time: TimeStamp, nav_warning: bool) -> bool {
        let period = if Self::is_bad_signal(gps) || nav_warning {
            ACCELERATED_UPDATE_TIME
        } else {
            DEFAULT_UPDATE_TIME
        };

        if self.check_satellites_changed(gps) {
            self.clock.reset();
        }

        if !self.clock.check_advance(time, period) {
            return false;
        }

        self.satellite_ids_available = gps.satellite_ids_available.is_valid();
        if self.satellite_ids_available {
            self.satellite_ids = gps.satellite_ids;
        }
        true
    }
}

impl Default for LoggerFRecord {
    fn default() -> Self {
        Self::new()
    }
}
