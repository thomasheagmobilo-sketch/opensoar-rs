// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Übersetzung von IGC/IGCFix.hpp / IGC/IGCFix.cpp.
//!
//! `NMEAInfo` (NMEA/Info.hpp) gehört zu einem anderen Modul. `IGCFix::Apply`
//! und `IGCWriter::LogPoint` lesen davon nur die Felder in [`NmeaInfoIgc`];
//! `Validity` wird dort ausschließlich als Wahrheitswert benutzt und daher
//! als `bool` geführt.

use basis_core::time::{BrokenDateTime, BrokenTime};
use basis_core::units::system::to_user_unit;
use basis_core::Unit;
use geo_core::GeoPoint;
use math_core::Angle;

/// Fix-Qualität aus NMEA/GPSState.hpp (Zahlenwerte wie `enum class FixQuality`).
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(u8)]
pub enum FixQuality {
    NoFix = 0,
    Gps = 1,
    Dgps = 2,
    Pps = 3,
    RealTimeKinematic = 4,
    FloatRtk = 5,
    Estimation = 6,
    ManualInput = 7,
    Simulation = 8,
}

impl FixQuality {
    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Gps,
            2 => Self::Dgps,
            3 => Self::Pps,
            4 => Self::RealTimeKinematic,
            5 => Self::FloatRtk,
            6 => Self::Estimation,
            7 => Self::ManualInput,
            8 => Self::Simulation,
            _ => Self::NoFix,
        }
    }
}

/// Der von IGC benutzte Ausschnitt aus `GPSState`.
#[derive(Clone, Debug)]
pub struct GpsStateIgc {
    pub fix_quality: FixQuality,
    pub satellites_used: i32,
    pub satellites_used_available: bool,
    pub satellite_ids: [i32; GpsStateIgc::MAXSATELLITES],
    pub hdop: f64,
}

impl GpsStateIgc {
    pub const MAXSATELLITES: usize = 12;
}

/// Der von IGC benutzte Ausschnitt aus `NMEAInfo`.
#[derive(Clone, Debug)]
pub struct NmeaInfoIgc {
    pub gps: GpsStateIgc,
    pub location_available: bool,
    pub location: GeoPoint,
    pub track_available: bool,
    pub track: Angle,
    pub ground_speed_available: bool,
    pub ground_speed: f64,
    pub airspeed_available: bool,
    pub true_airspeed: f64,
    pub indicated_airspeed: f64,
    pub gps_altitude_available: bool,
    pub gps_altitude: f64,
    pub baro_altitude_available: bool,
    pub baro_altitude: f64,
    pub pressure_altitude: f64,
    pub pressure_altitude_available: bool,
    pub time_available: bool,
    pub date_time_utc: BrokenDateTime,
    pub engine_noise_level_available: bool,
    pub engine_noise_level: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IgcFix {
    pub time: BrokenTime,
    pub location: GeoPoint,
    pub gps_valid: bool,
    pub gps_altitude: i32,
    pub pressure_altitude: i32,
    /// Engine noise level [0 to 999]. Negative if undefined.
    pub enl: i16,
    /// Forward thrust, e.g. engine rpm [0 to 999]. Negative if undefined.
    pub rpm: i16,
    /// Magnetic heading [degrees]. Negative if undefined.
    pub hdm: i16,
    /// True heading [degrees]. Negative if undefined.
    pub hdt: i16,
    /// Magnetic track [degrees]. Negative if undefined.
    pub trm: i16,
    /// True track [degrees]. Negative if undefined.
    pub trt: i16,
    /// Ground speed [km/h]. Negative if undefined.
    pub gsp: i16,
    /// Indicated airspeed [km/h]. Negative if undefined.
    pub ias: i16,
    /// True airspeed [km/h]. Negative if undefined.
    pub tas: i16,
    /// Satellites in use. Negative if undefined.
    pub siu: i16,
}

impl IgcFix {
    /// Das C++-Objekt hat keinen Konstruktor (Felder uninitialisiert); hier
    /// ein definierter Anfangszustand: alles 0, danach `clear()`.
    #[allow(clippy::new_without_default)] // API 1:1 zu C++-Konstruktor
    pub fn new() -> Self {
        let mut f = Self {
            time: BrokenTime::new(0, 0, 0),
            location: GeoPoint::zero(),
            gps_valid: false,
            gps_altitude: 0,
            pressure_altitude: 0,
            enl: 0,
            rpm: 0,
            hdm: 0,
            hdt: 0,
            trm: 0,
            trt: 0,
            gsp: 0,
            ias: 0,
            tas: 0,
            siu: 0,
        };
        f.clear();
        f
    }

    pub fn clear_extensions(&mut self) {
        self.enl = -1;
        self.rpm = -1;
        self.hdm = -1;
        self.hdt = -1;
        self.trm = -1;
        self.trt = -1;
        self.gsp = -1;
        self.ias = -1;
        self.tas = -1;
        self.siu = -1;
    }

    pub fn clear(&mut self) {
        self.time = BrokenTime::invalid();
        self.clear_extensions();
    }

    pub const fn is_defined(&self) -> bool {
        self.time.is_plausible()
    }

    /// `Apply(const NMEAInfo &)`: true, wenn dies ein gültiger neuer Fix ist.
    pub fn apply(&mut self, basic: &NmeaInfoIgc) -> bool {
        if !basic.time_available {
            return false;
        }

        if !self.is_defined() && !basic.location_available {
            return false;
        }

        /* "Use A for a 3D fix and V for a 2D fix (no GPS altitude) or for
        no GPS data" */
        self.gps_valid = basic.location_available && basic.gps_altitude_available;

        if basic.location_available {
            self.location = basic.location;
        }

        self.time = basic.date_time_utc.time;

        self.gps_altitude = if basic.gps_altitude_available { basic.gps_altitude as i32 } else { 0 };

        self.pressure_altitude = if basic.pressure_altitude_available {
            basic.pressure_altitude as i32
        } else if basic.baro_altitude_available {
            /* if there's only baro altitude and no QNH, assume baro
            altitude is good enough */
            basic.baro_altitude as i32
        } else {
            /* if all else fails, fall back to GPS altitude, to avoid
            application bugs (SeeYou is known for display errors) */
            self.gps_altitude
        };

        self.clear_extensions();

        self.enl = if basic.engine_noise_level_available {
            basic.engine_noise_level as i16
        } else {
            -1
        };

        self.trt = if basic.track_available { basic.track.degrees_value() as i16 } else { -1 };

        self.gsp = if basic.ground_speed_available {
            to_user_unit(basic.ground_speed, Unit::KilometerPerHour) as i16
        } else {
            -1
        };

        if basic.airspeed_available {
            self.ias = to_user_unit(basic.indicated_airspeed, Unit::KilometerPerHour) as i16;
            self.tas = to_user_unit(basic.true_airspeed, Unit::KilometerPerHour) as i16;
        }

        self.siu = if basic.gps.satellites_used_available { basic.gps.satellites_used as i16 } else { -1 };

        true
    }
}

