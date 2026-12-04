// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! NMEA/GPSState.cpp + .hpp (Zweig ANDROID/__APPLE__: nonexpiring_internal_gps vorhanden).
use crate::validity::{Validity, MINUTE, SECOND};
use basis_core::TimeStamp;

pub const MAXSATELLITES: usize = 12;

/// FixQuality ist ein uint8_t-Enum; (FixQuality)n schneidet auf 8 Bit.
pub type FixQuality = u8;
pub const FIX_NO_FIX: FixQuality = 0;

#[derive(Clone, Copy, Debug, Default)]
pub struct GpsState {
    pub fix_quality: FixQuality,
    pub fix_quality_available: Validity,
    pub satellites_used: i32,
    pub satellites_used_available: Validity,
    pub satellite_ids: [i32; MAXSATELLITES],
    pub satellite_ids_available: Validity,
    pub hdop: f64,
    pub pdop: f64,
    pub vdop: f64,
    pub real: bool,
    pub replay: bool,
    pub simulator: bool,
    pub nonexpiring_internal_gps: bool,
}

impl GpsState {
    pub fn reset(&mut self) {
        self.fix_quality = FIX_NO_FIX;
        self.fix_quality_available.clear();
        self.real = false;
        self.simulator = false;
        self.nonexpiring_internal_gps = false;
        self.satellites_used_available.clear();
        self.satellite_ids_available.clear();
        self.hdop = -1.0;
        self.pdop = -1.0;
        self.vdop = -1.0;
        self.replay = false;
    }

    pub fn expire(&mut self, now: TimeStamp) {
        if self.fix_quality_available.expire(now, 5 * SECOND) {
            self.fix_quality = FIX_NO_FIX;
        }
        self.satellites_used_available.expire(now, 5 * SECOND);
        self.satellite_ids_available.expire(now, MINUTE);
    }
}
