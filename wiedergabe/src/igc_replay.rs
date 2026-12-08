// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! `Replay/IgcReplay.cpp/.hpp`

use crate::abstract_replay::AbstractReplay;
use crate::line_reader::LineReader;
use basis_core::units::system::to_sys_unit;
use basis_core::{BrokenDate, BrokenTime, TimeStamp, Unit};
use geo_core::GeoPoint;
use igc::igc_parser::{igc_parse_date_record, igc_parse_extensions, igc_parse_fix};
use igc::{IgcExtensions, IgcFix};
use math_core::Angle;
use nmea::info::NmeaInfo;

pub struct IgcReplay {
    reader: Box<dyn LineReader>,
    extensions: IgcExtensions,
}

impl IgcReplay {
    pub fn new(reader: Box<dyn LineReader>) -> Self {
        let mut extensions = IgcExtensions::new();
        extensions.clear();
        Self { reader, extensions }
    }

    /// Parse a line. Returns true if a new fix was found.
    fn scan_buffer(&mut self, buffer: &[u8], fix: &mut IgcFix, basic: &mut NmeaInfo) -> bool {
        if igc_parse_fix(buffer, &self.extensions, fix) && fix.gps_valid {
            return true;
        }

        let mut date = BrokenDate::invalid();
        if igc_parse_date_record(buffer, &mut date) {
            basic.provide_date(date);
        } else {
            igc_parse_extensions(buffer, &mut self.extensions);
        }

        false
    }

    /// Read from the IGC file until a new fix was found. Returns false on end-of-file.
    fn read_point(&mut self, fix: &mut IgcFix, basic: &mut NmeaInfo) -> bool {
        while let Some(buffer) = self.reader.read_line() {
            if self.scan_buffer(&buffer, fix, basic) {
                return true;
            }
        }
        false
    }
}

impl AbstractReplay for IgcReplay {
    fn update(&mut self, basic: &mut NmeaInfo) -> bool {
        // `IGCFix fix;` ohne Konstruktor: das Original liest hier Nullen (Prüfbau: -ftrivial-auto-var-init=zero)
        let mut fix = IgcFix {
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

        // IgcReplay.cpp:54-60 wiederholt bis `fix.time.IsPlausible()`; jeder erfolgreich gelesene
        // Punkt hat die Zeit schon ueber IGCParseTime (`return time.IsPlausible()`) geprueft, die
        // Wiederholung ist unerreichbar.
        if !self.read_point(&mut fix, basic) {
            return false;
        }

        basic.clock = TimeStamp::new(fix.time.duration_since_midnight() as f64);
        basic.alive.update(basic.clock);
        basic.provide_time(basic.clock);

        basic.location = fix.location;
        basic.location_available.update(basic.clock);

        if fix.gps_altitude != 0 {
            basic.gps_altitude = fix.gps_altitude as f64;
            basic.gps_altitude_available.update(basic.clock);
        } else {
            basic.gps_altitude_available.clear();
        }

        if fix.pressure_altitude != 0 {
            basic.provide_pressure_altitude(fix.pressure_altitude as f64);
            basic.provide_baro_altitude_true(fix.pressure_altitude as f64);
        } else {
            basic.pressure_altitude_available.clear();
            basic.baro_altitude_available.clear();
        }

        if fix.enl >= 0 {
            basic.engine_noise_level = fix.enl as u32;
            basic.engine_noise_level_available.update(basic.clock);
        } else {
            basic.engine_noise_level_available.clear();
        }

        if fix.rpm >= 0 {
            basic.engine.revolutions_per_second = (fix.rpm as f64 / 60.0) as f32;
            basic.engine.revolutions_per_second_available.update(basic.clock);
        } else {
            basic.engine.revolutions_per_second_available.clear();
        }

        if fix.trt >= 0 {
            basic.track = Angle::degrees(fix.trt as f64);
            basic.track_available.update(basic.clock);
        } else {
            basic.track_available.clear();
        }

        if fix.gsp >= 0 {
            basic.ground_speed = to_sys_unit(fix.gsp as f64, Unit::KilometerPerHour);
            basic.ground_speed_available.update(basic.clock);
        } else {
            basic.ground_speed_available.clear();
        }

        if fix.ias >= 0 {
            let ias = to_sys_unit(fix.ias as f64, Unit::KilometerPerHour);
            if fix.tas >= 0 {
                basic.provide_both_airspeeds(ias, to_sys_unit(fix.tas as f64, Unit::KilometerPerHour));
            } else {
                let altitude = basic.pressure_altitude;
                basic.provide_indicated_airspeed_with_altitude(ias, altitude);
            }
        } else if fix.tas >= 0 {
            basic.provide_true_airspeed(to_sys_unit(fix.tas as f64, Unit::KilometerPerHour));
        }

        if fix.siu >= 0 {
            basic.gps.satellites_used = fix.siu as i32;
            basic.gps.satellites_used_available.update(basic.clock);
        }

        basic.gps.real = false;
        basic.gps.replay = true;
        basic.gps.simulator = false;

        true
    }
}
