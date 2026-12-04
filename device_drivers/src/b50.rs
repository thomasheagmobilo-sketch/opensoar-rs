// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/BorgeltB50.cpp (nur ParseNMEA/PBB50). Senden (CAI302-PutXxx) nicht übersetzt.
use crate::util::*;
use crate::Device;
use basis_core::atmosphere::temperature::Temperature;
use basis_core::units::system::to_sys_unit;
use basis_core::Unit;
use nmea::checksum::verify_nmea_checksum;
use nmea::ext::{FLIGHT_CIRCLING, FLIGHT_CRUISE};
use nmea::info::NmeaInfo;
use nmea::input_line::NmeaInputLine;

pub struct B50Device;

/// std::clamp(value, lo, hi) für double (NaN bleibt NaN).
pub fn clamp(v: f64, lo: f64, hi: f64) -> f64 {
    if v < lo { lo } else if hi < v { hi } else { v }
}

fn pbb50(line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
    let vtas = rc_f64(line);
    let clock = info.clock;
    if let Some(v) = rc_f64(line) {
        info.provide_total_energy_vario(to_sys_unit(v, Unit::Knots));
    }
    if let Some(v) = rc_f64(line) {
        info.settings.provide_mac_cready(to_sys_unit(v, Unit::Knots), clock);
    }
    let ias2 = rc_f64(line);
    match (ias2, vtas) {
        (Some(v), Some(t)) => info.provide_both_airspeeds(
            to_sys_unit(v.sqrt(), Unit::Knots),
            to_sys_unit(t, Unit::Knots),
        ),
        _ => {
            if let Some(t) = vtas {
                info.provide_true_airspeed(to_sys_unit(t, Unit::Knots));
            }
        }
    }
    if let Some(v) = rc_f64(line) {
        info.settings.provide_bugs(1. - clamp(v, 0., 30.) / 100., clock);
    }
    if let Some(b) = rc_f64(line) {
        info.settings.provide_ballast_overload(b, clock);
    }
    match line.read_int(-1) {
        0 => info.switch_state.flight_mode = FLIGHT_CRUISE,
        1 => info.switch_state.flight_mode = FLIGHT_CIRCLING,
        _ => {}
    }
    let t = rc_f64(line);
    info.temperature_available = t.is_some();
    if let Some(v) = t {
        info.temperature = Temperature::from_celsius(v);
    }
    true
}

impl Device for B50Device {
    fn parse_nmea(&mut self, string: &[u8], info: &mut NmeaInfo) -> bool {
        if !verify_nmea_checksum(string) {
            return false;
        }
        let mut line = NmeaInputLine::new(string);
        let t = line.read_view();
        if t == b"$PBB50" {
            pbb50(&mut line, info)
        } else {
            false
        }
    }
}
