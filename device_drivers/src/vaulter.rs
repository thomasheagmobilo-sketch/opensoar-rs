// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/Vaulter.cpp (nur ParseNMEA). Senden nicht übersetzt.
use crate::util::*;
use crate::Device;
use geo_core::SpeedVector;
use math_core::Angle;
use nmea::checksum::verify_nmea_checksum;
use nmea::ext::{FLIGHT_CIRCLING, FLIGHT_CRUISE};
use nmea::info::NmeaInfo;
use nmea::input_line::NmeaInputLine;

pub struct VaulterDevice;

fn parse_pitv3(line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
    if let Some(v) = rc_f64(line) {
        info.attitude.bank_angle_available.update(info.clock);
        info.attitude.bank_angle = Angle::degrees(v);
    }
    if let Some(v) = rc_f64(line) {
        info.attitude.pitch_angle_available.update(info.clock);
        info.attitude.pitch_angle = Angle::degrees(v);
    }
    let mut heading = Angle::zero();
    if line.read_bearing(&mut heading) {
        info.attitude.heading_available.update(info.clock);
        info.attitude.heading = heading;
    }
    if let Some(v) = rc_f64(line) {
        info.provide_indicated_airspeed(v);
    }
    if let Some(v) = rc_f64(line) {
        info.acceleration.provide_g_load(v, true);
    }
    true
}

fn parse_pitv4(line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
    if let Some(v) = rc_f64(line) {
        info.provide_total_energy_vario(v);
    }
    true
}

fn parse_pitv5(line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
    let norm = rc_f64(line);
    let mut bearing = Angle::zero();
    let bearing_valid = line.read_bearing(&mut bearing);
    if let (Some(n), true) = (norm, bearing_valid) {
        info.provide_external_wind(SpeedVector::new(bearing, n));
    }
    let _ = rc_f64(line);
    let _ = rc_f64(line);
    match line.read_int(-1) {
        1 => info.switch_state.flight_mode = FLIGHT_CRUISE,
        0 => info.switch_state.flight_mode = FLIGHT_CIRCLING,
        _ => {}
    }
    if let Some(v) = rc_f64(line) {
        let clock = info.clock;
        info.settings.provide_mac_cready(v, clock);
    }
    true
}

impl Device for VaulterDevice {
    fn parse_nmea(&mut self, string: &[u8], info: &mut NmeaInfo) -> bool {
        if !verify_nmea_checksum(string) {
            return false;
        }
        let mut line = NmeaInputLine::new(string);
        let t = line.read_view();
        if t == b"$PITV3" {
            parse_pitv3(&mut line, info)
        } else if t == b"$PITV4" {
            parse_pitv4(&mut line, info)
        } else if t == b"$PITV5" {
            parse_pitv5(&mut line, info)
        } else {
            false
        }
    }
}
