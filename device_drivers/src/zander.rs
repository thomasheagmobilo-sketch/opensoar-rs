// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/Zander.cpp (ParseNMEA).
use crate::util::*;
use crate::Device;
use basis_core::units::system::to_sys_unit;
use basis_core::Unit;
use geo_core::SpeedVector;
use math_core::Angle;
use nmea::checksum::verify_nmea_checksum;
use nmea::ext::{FLIGHT_CIRCLING, FLIGHT_CRUISE, FLIGHT_UNKNOWN};
use nmea::info::NmeaInfo;
use nmea::input_line::NmeaInputLine;

pub struct ZanderDevice;

fn pzan1(line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
    if let Some(v) = rc_f64(line) {
        info.provide_baro_altitude_true(v);
    }
    true
}

fn pzan2(line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
    if let Some(v) = rc_f64(line) {
        info.provide_true_airspeed(to_sys_unit(v, Unit::KilometerPerHour));
    }
    if let Some(w) = rc_f64(line) {
        info.provide_total_energy_vario((w - 10000.) / 100.);
    }
    true
}

fn pzan3(line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
    line.skip_n(3);
    let mut direction = Angle::zero();
    if !line.read_bearing(&mut direction) {
        return false;
    }
    let Some(speed) = rc_int(line) else { return false };
    let mut okay = line.read_first_char();
    if okay == b'V' {
        okay = line.read_first_char();
        if okay == b'V' {
            return true;
        }
        if okay != b'A' {
            line.skip();
            okay = line.read_first_char();
        }
    }
    if okay == b'A' {
        info.provide_external_wind(SpeedVector::new(direction, to_sys_unit(speed as f64, Unit::KilometerPerHour)));
    }
    true
}

fn pzan4(line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
    if let Some(mc) = rc_f64(line) {
        let clock = info.clock;
        info.settings.provide_mac_cready(mc, clock);
    }
    true
}

fn pzan5(line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
    let state = line.read_view();
    info.switch_state.flight_mode = if state == b"SF" {
        FLIGHT_CRUISE
    } else if state == b"VA" {
        FLIGHT_CIRCLING
    } else {
        FLIGHT_UNKNOWN
    };
    true
}

impl Device for ZanderDevice {
    fn parse_nmea(&mut self, string: &[u8], info: &mut NmeaInfo) -> bool {
        if !verify_nmea_checksum(string) {
            return false;
        }
        let mut line = NmeaInputLine::new(string);
        let t = line.read_view();
        if t == b"$PZAN1" {
            pzan1(&mut line, info)
        } else if t == b"$PZAN2" {
            pzan2(&mut line, info)
        } else if t == b"$PZAN3" {
            pzan3(&mut line, info)
        } else if t == b"$PZAN4" {
            pzan4(&mut line, info)
        } else if t == b"$PZAN5" {
            pzan5(&mut line, info)
        } else {
            false
        }
    }
}
