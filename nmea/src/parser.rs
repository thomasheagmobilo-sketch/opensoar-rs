// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Parser.cpp + Parser.hpp
use crate::c_parse::strtod;
use crate::checksum::verify_nmea_checksum;
use crate::flarm_parser::{parse_pflaa, parse_pflae, parse_pflau, parse_pflav};
use crate::info::NmeaInfo;
use crate::input_line::NmeaInputLine;
use basis_core::units::system::to_sys_unit;
use basis_core::{BrokenDate, BrokenTime, TimeStamp, Unit};
use geo_core::geoid::egm96;
use geo_core::{GeoPoint, SpeedVector};
use math_core::Angle;

pub struct NmeaParser {
    pub real: bool,
    pub use_geoid: bool,
    pub last_time: TimeStamp,
}

impl Default for NmeaParser {
    fn default() -> Self {
        Self::new()
    }
}

fn is_alpha_ascii(c: u8) -> bool {
    c.is_ascii_alphabetic()
}

fn nav_warn(c: u8) -> bool {
    c != b'A'
}

/// from_chars<unsigned> über den ganzen Bereich: nur Ziffern, nicht leer, kein Überlauf.
fn parse_integer_u32(s: &[u8]) -> Option<u32> {
    if s.is_empty() || !s.iter().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let mut v: u64 = 0;
    for &c in s {
        v = v * 10 + (c - b'0') as u64;
        if v > u32::MAX as u64 {
            return None;
        }
    }
    Some(v as u32)
}

#[allow(clippy::manual_range_contains)] // bitgleich zu C++: NaN-Verhalten von x<a||x>b
fn read_geo_angle(line: &mut NmeaInputLine, a: &mut Angle) -> bool {
    // char buffer[32]: Read(buffer, 32) kürzt auf 31 Zeichen
    let mut buffer = line.read_str(32);
    buffer.push(0);
    let dot = match buffer.iter().position(|&c| c == b'.') {
        Some(d) => d,
        // dot == nullptr zählt als < buffer+3
        None => return false,
    };
    if dot < 3 {
        return false;
    }
    let (x, endptr) = strtod(&buffer, dot - 2);
    // *endptr != 0
    if x < 0.0 || x >= 60.0 || buffer[endptr] != 0 {
        return false;
    }
    let degrees = match parse_integer_u32(&buffer[..dot - 2]) {
        Some(d) => d,
        None => return false,
    };
    if degrees > 180 {
        return false;
    }
    *a = Angle::degrees(degrees as f64 + x / 60.0);
    true
}

fn read_double_and_char(line: &mut NmeaInputLine, d: &mut f64, ch: &mut u8) -> bool {
    let success = line.read_checked_f64(d);
    *ch = line.read_first_char();
    success
}

fn read_latitude(line: &mut NmeaInputLine, value_r: &mut Angle) -> bool {
    let mut value = Angle::zero();
    if !read_geo_angle(line, &mut value) {
        return false;
    }
    let ch = line.read_one_char();
    if ch == b'S' {
        value.flip();
    } else if ch != b'N' {
        return false;
    }
    *value_r = value;
    true
}

fn read_longitude(line: &mut NmeaInputLine, value_r: &mut Angle) -> bool {
    let mut value = Angle::zero();
    if !read_geo_angle(line, &mut value) {
        return false;
    }
    let ch = line.read_one_char();
    if ch == b'W' {
        value.flip();
    } else if ch != b'E' {
        return false;
    }
    *value_r = value;
    true
}

fn read_altitude(line: &mut NmeaInputLine, value_r: &mut f64) -> bool {
    let mut value = 0.0;
    let mut format = 0u8;
    if !read_double_and_char(line, &mut value, &mut format) {
        return false;
    }
    if format == b'f' || format == b'F' {
        value = to_sys_unit(value, Unit::Feet);
    }
    *value_r = value;
    true
}

fn read_variation(line: &mut NmeaInputLine, value_r: &mut Angle) -> bool {
    let mut value = 0.0;
    if !line.read_checked_f64(&mut value) {
        return false;
    }
    let ch = line.read_one_char();
    if ch == b'W' {
        value = -value;
    } else if ch != b'E' {
        return false;
    }
    *value_r = Angle::degrees(value);
    true
}

fn is_midnight_wraparound(this_time: TimeStamp, last_time: TimeStamp) -> bool {
    this_time.value < 3600.0 && last_time.value >= 23.0 * 3600.0
}

fn time_has_advanced_pure(this_time: TimeStamp, last_time: TimeStamp) -> bool {
    this_time.value >= last_time.value || is_midnight_wraparound(this_time, last_time)
}

impl NmeaParser {
    pub fn new() -> Self {
        let mut p = Self { real: true, use_geoid: true, last_time: TimeStamp::new(0.0) };
        p.reset();
        p
    }

    pub fn reset(&mut self) {
        self.real = true;
        self.use_geoid = true;
        self.last_time = TimeStamp::new(0.0);
    }

    /// `string` ohne NUL-Ende (Zeichen ab dem ersten NUL werden ignoriert).
    pub fn parse_line(&mut self, string: &[u8], info: &mut NmeaInfo) -> bool {
        let len = string.iter().position(|&c| c == 0).unwrap_or(string.len());
        let string = &string[..len];
        if string.is_empty() || string[0] != b'$' {
            return false;
        }
        if !verify_nmea_checksum(string) {
            return false;
        }
        let mut line = NmeaInputLine::new(string);
        let t = line.read_view();
        if t.len() < 6 {
            return false;
        }
        if is_alpha_ascii(t[1]) && is_alpha_ascii(t[2]) {
            let type2 = &t[3..];
            if type2 == b"GSA" {
                return self.gsa(&mut line, info);
            }
            if type2 == b"GLL" {
                return self.gll(&mut line, info);
            }
            if type2 == b"RMC" {
                return self.rmc(&mut line, info);
            }
            if type2 == b"GGA" {
                return self.gga(&mut line, info);
            }
            if type2 == b"HDM" {
                return self.hdm(&mut line, info);
            }
            if type2 == b"MWV" {
                return self.mwv(&mut line, info);
            }
        }
        if t[1] == b'P' {
            let type2 = &t[1..];
            if type2 == b"PTAS1" {
                return self.ptas1(&mut line, info);
            }
            if type2 == b"PFLAE" {
                parse_pflae(&mut line, &mut info.flarm.error, info.clock);
                return true;
            }
            if type2 == b"PFLAV" {
                parse_pflav(&mut line, &mut info.flarm.version, info.clock);
                return true;
            }
            if type2 == b"PFLAA" {
                parse_pflaa(&mut line, &mut info.flarm.traffic, info.clock);
                return true;
            }
            if type2 == b"PFLAU" {
                parse_pflau(&mut line, &mut info.flarm.status, info.clock);
                return true;
            }
            if type2 == b"PGRMZ" {
                return self.rmz(&mut line, info);
            }
            return false;
        }
        false
    }

    pub fn read_geo_point(line: &mut NmeaInputLine, value_r: &mut GeoPoint) -> bool {
        let mut value = GeoPoint::zero();
        let latitude_valid = read_latitude(line, &mut value.latitude);
        let longitude_valid = read_longitude(line, &mut value.longitude);
        if latitude_valid && longitude_valid {
            *value_r = value;
            true
        } else {
            false
        }
    }

    pub fn time_has_advanced(&mut self, this_time: TimeStamp, info: &mut NmeaInfo) -> bool {
        if !time_has_advanced_pure(this_time, self.last_time) {
            self.last_time = this_time;
            false
        } else {
            info.time = this_time;
            info.time_available.update(info.clock);
            self.last_time = this_time;
            true
        }
    }

    pub fn read_date(line: &mut NmeaInputLine, date: &mut BrokenDate) -> bool {
        let s = line.read_view();
        if s.len() != 6 {
            return false;
        }
        let day = parse_integer_u32(&s[0..2]);
        let month = parse_integer_u32(&s[2..4]);
        let year = parse_integer_u32(&s[4..6]);
        let (day, month, year) = match (day, month, year) {
            (Some(d), Some(m), Some(y)) => (d, m, y),
            _ => return false,
        };
        let mut new_value = BrokenDate::new(0, 0, 0);
        new_value.year = (year + 2000) as u16;
        new_value.month = month as u8;
        new_value.day = day as u8;
        new_value.day_of_week = -1;
        if !new_value.is_plausible() {
            return false;
        }
        *date = new_value;
        true
    }

    pub fn read_time(line: &mut NmeaInputLine, broken_time: &mut BrokenTime, time_of_day_s: &mut TimeStamp) -> bool {
        let mut value = 0.0;
        if !line.read_checked_f64(&mut value) || value < 0.0 {
            return false;
        }
        let hour = (value / 10000.0) as u32;
        if hour >= 24 {
            return false;
        }
        let minute = ((value / 100.0) as u32).wrapping_sub(hour.wrapping_mul(100));
        if minute >= 60 {
            return false;
        }
        let second = value - (hour * 10000 + minute * 100) as f64;
        if second >= 60.0 {
            return false;
        }
        *broken_time = BrokenTime::new(hour, minute, second as u32);
        *time_of_day_s = TimeStamp::new(broken_time.duration_since_midnight() as f64);
        true
    }

    fn gsa(&mut self, line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
        line.skip();
        if line.read_int(0) == 1 {
            info.location_available.clear();
        }
        for i in 0..crate::gps_state::MAXSATELLITES {
            info.gps.satellite_ids[i] = line.read_int(0);
        }
        info.gps.satellite_ids_available.update(info.clock);
        info.gps.pdop = line.read_double(-1.0);
        info.gps.hdop = line.read_double(-1.0);
        info.gps.vdop = line.read_double(-1.0);
        true
    }

    fn gll(&mut self, line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
        let mut location = GeoPoint::zero();
        let valid_location = Self::read_geo_point(line, &mut location);
        let mut this_time = TimeStamp::new(0.0);
        if !Self::read_time(line, &mut info.date_time_utc.time, &mut this_time) {
            return true;
        }
        let gps_valid = !nav_warn(line.read_first_char());
        if !self.time_has_advanced(this_time, info) {
            return true;
        }
        if !gps_valid {
            info.location_available.clear();
        } else if valid_location {
            info.location_available.update(info.clock);
        }
        if valid_location {
            info.location = location;
        }
        info.gps.real = self.real;
        info.gps.nonexpiring_internal_gps = false;
        true
    }

    fn rmc(&mut self, line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
        let mut this_time = TimeStamp::new(0.0);
        if !Self::read_time(line, &mut info.date_time_utc.time, &mut this_time) {
            return true;
        }
        let gps_valid = !nav_warn(line.read_first_char());
        let mut location = GeoPoint::zero();
        let valid_location = Self::read_geo_point(line, &mut location);
        let mut speed = 0.0;
        let ground_speed_available = line.read_checked_f64(&mut speed);
        let mut track = Angle::zero();
        let track_available = line.read_bearing(&mut track);
        Self::read_date(line, &mut info.date_time_utc.date);
        let mut variation = Angle::zero();
        let variation_available = read_variation(line, &mut variation);
        if !self.time_has_advanced(this_time, info) {
            return true;
        }
        if !gps_valid {
            info.location_available.clear();
        } else if valid_location {
            info.location_available.update(info.clock);
        }
        if valid_location {
            info.location = location;
        }
        if ground_speed_available {
            info.ground_speed = to_sys_unit(speed, Unit::Knots);
            info.ground_speed_available.update(info.clock);
        }
        if track_available && info.movement_detected() {
            info.track = track;
            info.track_available.update(info.clock);
        }
        if !variation_available {
            info.variation_available.clear();
        } else {
            info.variation = variation;
            info.variation_available.update(info.clock);
        }
        info.gps.real = self.real;
        info.gps.nonexpiring_internal_gps = false;
        true
    }

    fn hdm(&mut self, line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
        let mut heading = Angle::zero();
        let heading_available = line.read_bearing(&mut heading);
        if !heading_available {
            info.attitude.heading_available.clear();
        } else {
            info.attitude.heading = heading;
            info.attitude.heading_available.update(info.clock);
        }
        true
    }

    fn gga(&mut self, line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
        let mut this_time = TimeStamp::new(0.0);
        if !Self::read_time(line, &mut info.date_time_utc.time, &mut this_time) {
            return true;
        }
        let mut location = GeoPoint::zero();
        let _valid_location = Self::read_geo_point(line, &mut location);

        let mut fix_quality = 0u32;
        if line.read_checked_u32(&mut fix_quality) {
            info.gps.fix_quality = fix_quality as u8;
            info.gps.fix_quality_available.update(info.clock);
        }
        let mut satellites_used = 0u32;
        if line.read_checked_u32(&mut satellites_used) {
            info.gps.satellites_used = satellites_used as i32;
            info.gps.satellites_used_available.update(info.clock);
        }
        if !self.time_has_advanced(this_time, info) {
            return true;
        }
        info.gps.real = self.real;
        info.gps.nonexpiring_internal_gps = false;
        info.gps.hdop = line.read_double(-1.0);

        let mut alt = info.gps_altitude;
        let altitude_available = read_altitude(line, &mut alt);
        if altitude_available {
            info.gps_altitude = alt;
            info.gps_altitude_available.update(info.clock);
        } else {
            info.gps_altitude_available.clear();
        }
        let mut geoid_separation = 0.0;
        if read_altitude(line, &mut geoid_separation) {
            if !altitude_available {
                info.gps_altitude = geoid_separation;
                info.gps_altitude_available.update(info.clock);
            }
        } else if self.use_geoid && info.location_available.is_valid() {
            geoid_separation = egm96::lookup_separation(&info.location);
            info.gps_altitude -= geoid_separation;
        }
        true
    }

    fn rmz(&mut self, line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
        let mut value = 0.0;
        if read_altitude(line, &mut value) {
            if info.flarm.is_detected() {
                info.provide_weak_pressure_altitude(value);
                info.clear_weak_baro_altitude();
            } else {
                info.provide_weak_baro_altitude(value);
                info.clear_weak_pressure_altitude();
            }
        }
        true
    }

    fn ptas1(&mut self, line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
        let mut vario = 0.0;
        if line.read_checked_f64(&mut vario) {
            vario = to_sys_unit((vario - 200.0) / 10.0, Unit::Knots);
            info.provide_total_energy_vario(vario);
        }
        line.skip();
        let mut baro_altitude = 0.0;
        if line.read_checked_f64(&mut baro_altitude) {
            baro_altitude = to_sys_unit(baro_altitude - 2000.0, Unit::Feet);
            info.provide_pressure_altitude(baro_altitude);
        }
        let mut vtas = 0.0;
        if line.read_checked_f64(&mut vtas) {
            info.provide_true_airspeed(to_sys_unit(vtas, Unit::Knots));
        }
        true
    }

    fn mwv(&mut self, line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
        let mut winddir = Angle::zero();
        if !line.read_bearing(&mut winddir) {
            return false;
        }
        let _ch = line.read_one_char();
        let mut windspeed = 0.0;
        if !line.read_checked_f64(&mut windspeed) {
            return false;
        }
        let ch = line.read_one_char();
        match ch {
            b'N' => windspeed = to_sys_unit(windspeed, Unit::Knots),
            b'K' => windspeed = to_sys_unit(windspeed, Unit::KilometerPerHour),
            b'M' => windspeed = to_sys_unit(windspeed, Unit::MeterPerSecond),
            _ => return false,
        }
        info.provide_external_wind(SpeedVector::new(winddir, windspeed));
        true
    }
}
