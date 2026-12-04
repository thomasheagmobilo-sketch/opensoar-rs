// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/Vega/Parser.cpp (ParseNMEA, PDSWC, PDAAV, PDVSC, PDVDV, PDVDS, PDVVT, PDTSM, PDVSD).
//! Der Zustand (settings-Map, volatile_data, detected) wird mitgeführt, wirkt aber nicht auf NMEAInfo.
//! NICHT ÜBERSETZT: Senden (SendSetting/RequestSetting/PutMacCready/PutQNH), OnCalculatedUpdate, LinkTimeout.
use crate::util::*;
use crate::Device;
use basis_core::atmosphere::temperature::Temperature;
use nmea::ext::*;
use nmea::info::NmeaInfo;
use nmea::input_line::NmeaInputLine;
use std::collections::HashMap;

#[derive(Default)]
pub struct VegaDevice {
    detected: bool,
    volatile_mc: u32,
    settings: HashMap<Vec<u8>, i32>,
}

fn pdswc(line: &mut NmeaInputLine, info: &mut NmeaInfo, volatile_mc: &mut u32) -> bool {
    if let Some(value) = rc_uint(line) {
        let clock = info.clock;
        if info.settings.provide_mac_cready(value as f64 / 10., clock) {
            *volatile_mc = value;
        }
    }
    let switches = &mut info.switch_state;
    let vs = &mut switches.vega;
    vs.inputs = line.read_hex(0);
    vs.outputs = line.read_hex(0);

    switches.flap_position = if vs.get_flap_landing() {
        FLAP_LANDING
    } else if vs.get_flap_zero() {
        FLAP_NEUTRAL
    } else if vs.get_flap_negative() {
        FLAP_NEGATIVE
    } else if vs.get_flap_positive() {
        FLAP_POSITIVE
    } else {
        FLAP_UNKNOWN
    };
    switches.user_switch = if vs.get_user_switch_middle() {
        USER_MIDDLE
    } else if vs.get_user_switch_up() {
        USER_UP
    } else if vs.get_user_switch_down() {
        USER_DOWN
    } else {
        USER_UNKNOWN
    };
    switches.airbrake_state = if vs.get_airbrake_locked() {
        AIRBRAKE_LOCKED
    } else if vs.get_airbrake_not_locked() {
        AIRBRAKE_NOT_LOCKED
    } else {
        AIRBRAKE_UNKNOWN
    };
    switches.flight_mode = if vs.get_circling() { FLIGHT_CIRCLING } else { FLIGHT_CRUISE };

    if let Some(value) = rc_uint(line) {
        info.voltage = value as f64 / 10.;
        info.voltage_available.update(info.clock);
    }
    true
}

fn pdaav(line: &mut NmeaInputLine) -> bool {
    let _ = line.read_int(0);
    let _ = line.read_int(0);
    let _ = line.read_int(0);
    true
}

fn pdvdv(line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
    if let Some(value) = rc_int(line) {
        info.provide_total_energy_vario(value as f64 / 10.);
    }
    let ias_value = rc_int(line);
    let tas_ratio = line.read_int(1024);
    if let Some(value) = ias_value {
        let ias = value as f64 / 10.;
        info.provide_both_airspeeds(ias, ias * tas_ratio as f64 / 1024.0);
    }
    if let Some(value) = rc_int(line) {
        info.provide_pressure_altitude(value as f64);
    }
    true
}

fn pdvds(line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
    let accel_x = line.read_int(0);
    let accel_z = line.read_int(0);
    let mag = (accel_x as f64).hypot(accel_z as f64);
    info.acceleration.provide_g_load(mag / 100., true);
    line.skip();
    info.stall_ratio = line.read_double(0.);
    info.stall_ratio_available.update(info.clock);
    if let Some(value) = rc_int(line) {
        info.provide_netto_vario(value as f64 / 10.);
    }
    true
}

fn pdvvt(line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
    let t = rc_int(line);
    info.temperature_available = t.is_some();
    if let Some(value) = t {
        info.temperature = Temperature::from_kelvin(value as f64 / 10.);
    }
    let mut h = info.humidity;
    info.humidity_available = line.read_checked_f64(&mut h);
    info.humidity = h;
    true
}

fn pdtsm(line: &mut NmeaInputLine) -> bool {
    line.skip();
    let message = line.rest().to_vec();
    let buffer = set_ascii(&message, 256);
    add_message(b"VEGA:", Some(&buffer));
    true
}

impl VegaDevice {
    fn pdvsc(&mut self, line: &mut NmeaInputLine) -> bool {
        let _responsetype = line.read_view();
        let name = line.read_view();
        if name == b"ERROR" {
            return true;
        }
        let mut value = line.read_int(0);
        if name == b"ToneDeadbandCruiseLow" || name == b"ToneDeadbandCirclingLow" {
            let neg = value.wrapping_neg();
            value = if value < neg { neg } else { value };
        }
        self.settings.insert(name, value);
        true
    }
}

impl Device for VegaDevice {
    fn parse_nmea(&mut self, string: &[u8], info: &mut NmeaInfo) -> bool {
        let mut line = NmeaInputLine::new(string);
        let t = line.read_view();
        if t.starts_with(b"$PD") {
            self.detected = true;
        }
        let _ = self.detected;
        if t == b"$PDSWC" {
            pdswc(&mut line, info, &mut self.volatile_mc)
        } else if t == b"$PDAAV" {
            pdaav(&mut line)
        } else if t == b"$PDVSC" {
            self.pdvsc(&mut line)
        } else if t == b"$PDVDV" {
            pdvdv(&mut line, info)
        } else if t == b"$PDVDS" {
            pdvds(&mut line, info)
        } else if t == b"$PDVVT" {
            pdvvt(&mut line, info)
        } else if t == b"$PDVSD" {
            let message = line.rest().to_vec();
            let buffer = set_ascii(&message, 256);
            add_message(&buffer, None);
            true
        } else if t == b"$PDTSM" {
            pdtsm(&mut line)
        } else {
            false
        }
    }
}
