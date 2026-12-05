// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/XCTracer/Parser.cpp ($LXWP0, $XCTRC).
//! UB-Bereich: ReadCheckedRange mit NaN-Eingabe ((unsigned)NaN) wird nicht nachgebildet.
use crate::util::*;
use crate::Device;
use basis_core::atmosphere::pressure::AtmosphericPressure;
use basis_core::{BrokenDate, TimeStamp};
use geo_core::GeoPoint;
use math_core::Angle;
use nmea::checksum::verify_nmea_checksum;
use nmea::info::NmeaInfo;
use nmea::input_line::NmeaInputLine;

pub struct XcTracerDevice {
    last_time: TimeStamp,
    last_date: BrokenDate,
}

impl XcTracerDevice {
    #[allow(clippy::new_without_default)] // API 1:1 zu C++-Konstruktor
    pub fn new() -> Self {
        Self { last_time: TimeStamp::undefined(), last_date: BrokenDate::invalid() }
    }
}

fn read_checked_range_u(line: &mut NmeaInputLine, value_r: &mut u32, min: u32, max: u32) -> bool {
    let Some(value) = rc_f64(line) else { return false };
    if value < min as f64 || value > max as f64 {
        return false;
    }
    *value_r = value as u32;
    true
}

fn read_checked_range_d(line: &mut NmeaInputLine, value_r: &mut f64, min: f64, max: f64) -> bool {
    let Some(value) = rc_f64(line) else { return false };
    if value < min || value > max {
        return false;
    }
    *value_r = value;
    true
}

fn lxwp0(line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
    line.skip_n(2);
    if let Some(v) = rc_f64(line) {
        info.provide_pressure_altitude(v);
    }
    if let Some(v) = rc_f64(line) {
        info.provide_total_energy_vario(v);
    }
    line.skip_n(5);
    let mut track = Angle::zero();
    if line.read_bearing(&mut track) {
        info.track = track;
        info.track_available.update(info.clock);
    }
    true
}

impl XcTracerDevice {
    fn xctrc(&mut self, line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
        let mut valid_fields = 0;
        let (mut year, mut month, mut day) = (0u32, 0u32, 0u32);
        valid_fields += read_checked_range_u(line, &mut year, 1800, 2500) as i32;
        valid_fields += read_checked_range_u(line, &mut month, 1, 12) as i32;
        valid_fields += read_checked_range_u(line, &mut day, 1, 31) as i32;
        let (mut hour, mut minute, mut second, mut centisecond) = (0u32, 0u32, 0u32, 0u32);
        valid_fields += read_checked_range_u(line, &mut hour, 0, 23) as i32;
        valid_fields += read_checked_range_u(line, &mut minute, 0, 59) as i32;
        valid_fields += read_checked_range_u(line, &mut second, 0, 59) as i32;
        valid_fields += read_checked_range_u(line, &mut centisecond, 0, 99) as i32;
        let (mut latitude, mut longitude) = (0.0f64, 0.0f64);
        valid_fields += read_checked_range_d(line, &mut latitude, -90.0, 90.0) as i32;
        valid_fields += read_checked_range_d(line, &mut longitude, -180.0, 180.0) as i32;

        if valid_fields == 3 + 4 + 2 {
            let date = BrokenDate::new(year, month, day);
            let time = TimeStamp::new(
                hour as f64 * 3600.0 + minute as f64 * 60.0 + second as f64 + (centisecond * 10) as f64 / 1000.0,
            );
            let mut point = GeoPoint::zero();
            point.latitude = Angle::degrees(latitude);
            point.longitude = Angle::degrees(longitude);
            if time > self.last_time || date > self.last_date {
                self.last_time = time;
                self.last_date = date;
                info.time = time;
                info.time_available.update(info.clock);
                info.date_time_utc.time.hour = hour as u8;
                info.date_time_utc.time.minute = minute as u8;
                info.date_time_utc.time.second = second as u8;
                info.provide_date(date);
                info.location = point;
                info.location_available.update(info.clock);
                info.gps.real = true;
            }
        }
        if let Some(v) = rc_f64(line) {
            info.gps_altitude = v;
            info.gps_altitude_available.update(info.clock);
            valid_fields += 1;
        }
        if let Some(v) = rc_f64(line) {
            info.ground_speed = v;
            info.ground_speed_available.update(info.clock);
            valid_fields += 1;
        }
        let mut track = Angle::zero();
        if line.read_bearing(&mut track) {
            if info.movement_detected() {
                info.track = track;
                info.track_available.update(info.clock);
            }
            valid_fields += 1;
        }
        if let Some(v) = rc_f64(line) {
            info.provide_total_energy_vario(v);
            valid_fields += 1;
        }
        line.skip_n(3);
        if let Some(v) = rc_f64(line) {
            info.provide_static_pressure(AtmosphericPressure::hecto_pascal(v));
            valid_fields += 1;
        }
        let mut value = 0.0;
        if read_checked_range_d(line, &mut value, 0.0, 100.0) {
            info.battery_level = value;
            info.battery_level_available.update(info.clock);
            valid_fields += 1;
        }
        let _ = valid_fields;
        true
    }
}

impl Device for XcTracerDevice {
    fn parse_nmea(&mut self, string: &[u8], info: &mut NmeaInfo) -> bool {
        if !verify_nmea_checksum(string) {
            return false;
        }
        let mut line = NmeaInputLine::new(string);
        let t = line.read_view();
        if t == b"$LXWP0" {
            lxwp0(&mut line, info)
        } else if t == b"$XCTRC" {
            self.xctrc(&mut line, info)
        } else {
            false
        }
    }
}
