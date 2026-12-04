// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Übersetzung von Logger/LoggerEPE.cpp (statische Elemente von `IGCWriter`).

use crate::igc_fix::{FixQuality, GpsStateIgc};

pub const fn get_hffxa_record() -> &'static [u8] {
    b"HFFXA050"
}

pub const fn get_i_record() -> &'static [u8] {
    b"I023638FXA3940SIU"
}

pub fn get_epe(gps: &GpsStateIgc) -> f64 {
    if gps.hdop < 0.0 {
        /* negative GPSState::hdop value means unknown */
        return 0.0;
    }

    match gps.fix_quality {
        FixQuality::Gps => gps.hdop * 18.2,
        FixQuality::Dgps => gps.hdop * 4.0,
        _ => 0.0,
    }
}

/// Satellites in use if logger fix quality is a valid gps
pub fn get_siu(gps: &GpsStateIgc) -> i32 {
    match gps.fix_quality {
        FixQuality::Gps | FixQuality::Dgps => {
            if gps.satellites_used_available {
                return gps.satellites_used;
            }
            0
        }
        _ => 0,
    }
}
