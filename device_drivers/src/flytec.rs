// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/Flytec/Parser.cpp (ParseNMEA, BRSF, VMVABD, FLYSEN).
//! NICHT ÜBERSETZT: Logger/Download, Register-Senden.
use crate::util::*;
use crate::Device;
use basis_core::atmosphere::pressure::AtmosphericPressure;
use basis_core::atmosphere::temperature::Temperature;
use basis_core::units::system::to_sys_unit;
use basis_core::{TimeStamp, Unit};
use geo_core::GeoPoint;
use math_core::Angle;
use nmea::checksum::verify_nmea_checksum;
use nmea::csv_line::CsvLine;
use nmea::info::NmeaInfo;
use nmea::input_line::NmeaInputLine;
use nmea::parser::NmeaParser;

pub struct FlytecDevice {
    parser: NmeaParser,
}

impl FlytecDevice {
    #[allow(clippy::new_without_default)] // API 1:1 zu C++-Konstruktor
    pub fn new() -> Self {
        let mut parser = NmeaParser::new();
        parser.last_time = TimeStamp::undefined();
        Self { parser }
    }
}

fn parse_brsf(line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
    if let Some(v) = rc_f64(line) {
        let s = to_sys_unit(v, Unit::KilometerPerHour);
        info.provide_both_airspeeds(s, s);
    }
    true
}

fn parse_vmvabd(line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
    let mut value = 0.0;
    let mut alt = info.gps_altitude;
    if line.read_checked_compare(&mut alt, b"M") {
        info.gps_altitude = alt;
        info.gps_altitude_available.update(info.clock);
    }
    if line.read_checked_compare(&mut value, b"M") {
        info.provide_baro_altitude_true(value);
    }
    line.skip_n(4);
    if line.read_checked_compare(&mut value, b"KH") {
        let s = to_sys_unit(value, Unit::KilometerPerHour);
        info.provide_both_airspeeds(s, s);
    }
    info.temperature_available = line.read_checked_compare(&mut value, b"C");
    if info.temperature_available {
        info.temperature = Temperature::from_celsius(value);
    }
    true
}

impl FlytecDevice {
    fn parse_flysen(&mut self, line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
        let mut line_copy = NmeaInputLine(CsvLine { buf: line.0.buf.clone(), data: line.0.data, end: line.0.end });
        line_copy.skip_n(8);
        let mut has_date_field = false;
        let mut validity = line_copy.read_first_char();
        if validity != b'A' && validity != b'V' {
            validity = line_copy.read_first_char();
            if validity != b'A' && validity != b'V' {
                return false;
            }
            has_date_field = true;
        }
        if has_date_field {
            NmeaParser::read_date(line, &mut info.date_time_utc.date);
        }
        let mut time = TimeStamp::new(0.0);
        if NmeaParser::read_time(line, &mut info.date_time_utc.time, &mut time)
            && !self.parser.time_has_advanced(time, info)
        {
            return true;
        }
        if validity == b'V' {
            line.skip_n(7);
        } else {
            let mut location = GeoPoint::zero();
            if NmeaParser::read_geo_point(line, &mut location) {
                info.location = location;
                info.location_available.update(info.clock);
            }
            let mut track = Angle::zero();
            if line.read_bearing(&mut track) {
                info.track = track;
                info.track_available.update(info.clock);
            }
            if let Some(gs) = rc_f64(line) {
                info.ground_speed = gs / 10.0;
                info.ground_speed_available.update(info.clock);
            }
            if let Some(alt) = rc_f64(line) {
                info.gps_altitude = alt;
                info.gps_altitude_available.update(info.clock);
            }
        }
        line.skip();
        if let Some(sat) = rc_uint(line) {
            info.gps.satellites_used = sat as i32;
            info.gps.satellites_used_available.update(info.clock);
        }
        if let Some(p) = rc_f64(line) {
            info.provide_static_pressure(AtmosphericPressure::pascal(p));
        }
        if let Some(a) = rc_f64(line) {
            info.provide_pressure_altitude(a);
        }
        if let Some(v) = rc_f64(line) {
            info.provide_total_energy_vario(v / 100.0);
        }
        if let Some(t) = rc_f64(line) {
            info.provide_true_airspeed(t / 10.0);
        }
        line.skip();
        let pcb = rc_f64(line);
        let balloon = rc_f64(line);
        if let Some(b) = balloon {
            info.temperature = Temperature::from_celsius(b);
            info.temperature_available = true;
        } else if let Some(p) = pcb {
            info.temperature = Temperature::from_celsius(p);
            info.temperature_available = true;
        }
        let b1 = rc_f64(line);
        let b2 = rc_f64(line);
        if let Some(x) = b1 {
            info.battery_level = if let Some(y) = b2 { (x + y) / 2.0 } else { x };
            info.battery_level_available.update(info.clock);
        } else if let Some(y) = b2 {
            info.battery_level = y;
            info.battery_level_available.update(info.clock);
        }
        true
    }
}

impl Device for FlytecDevice {
    fn parse_nmea(&mut self, string: &[u8], info: &mut NmeaInfo) -> bool {
        if !verify_nmea_checksum(string) {
            return false;
        }
        let mut line = NmeaInputLine::new(string);
        let t = line.read_view();
        if t == b"$BRSF" {
            parse_brsf(&mut line, info)
        } else if t == b"$VMVABD" {
            parse_vmvabd(&mut line, info)
        } else if t == b"$FLYSEN" {
            self.parse_flysen(&mut line, info)
        } else {
            false
        }
    }
}
