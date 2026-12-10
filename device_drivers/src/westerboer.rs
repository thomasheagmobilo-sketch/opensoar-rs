// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/Westerboer.cpp (nur ParseNMEA). Senden (PutMacCready/PutBugs) nicht übersetzt.
use crate::util::*;
use crate::Device;
use basis_core::atmosphere::temperature::Temperature;
use basis_core::units::system::to_sys_unit;
use basis_core::Unit;
use nmea::checksum::verify_nmea_checksum;
use nmea::ext::{FLIGHT_CIRCLING, FLIGHT_CRUISE, FLIGHT_UNKNOWN};
use nmea::info::NmeaInfo;
use nmea::input_line::NmeaInputLine;

pub struct WesterboerDevice;

fn pwes0(line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
    line.skip();
    if let Some(i) = rc_int(line)
        && (-999..=999).contains(&i) {
            info.provide_total_energy_vario(i as f64 / 10.);
        }
    line.skip();
    if let Some(i) = rc_int(line)
        && (-999..=999).contains(&i) {
            info.provide_netto_vario(i as f64 / 10.);
        }
    line.skip();
    line.skip();
    if let Some(a) = rc_uint(line)
        && a <= 99999 {
            info.provide_pressure_altitude(a as f64);
        }
    if let Some(a) = rc_uint(line)
        && a <= 99999 {
            info.provide_baro_altitude_true(a as f64);
        }
    let ias = rc_uint(line).filter(|&v| v <= 9999);
    let tas = rc_uint(line).filter(|&v| v <= 9999);
    match (ias, tas) {
        (Some(i), Some(t)) => info.provide_both_airspeeds(
            to_sys_unit(i as f64 / 10., Unit::KilometerPerHour),
            to_sys_unit(t as f64 / 10., Unit::KilometerPerHour),
        ),
        (None, Some(t)) => info.provide_true_airspeed(to_sys_unit(t as f64 / 10., Unit::KilometerPerHour)),
        _ => {}
    }
    if let Some(v) = rc_uint(line)
        && v <= 999 {
            info.voltage = v as f64 / 10.;
            info.voltage_available.update(info.clock);
        }
    if let Some(i) = rc_int(line)
        && (-999..=999).contains(&i) {
            info.temperature = Temperature::from_celsius(i as f64 / 10.);
            info.temperature_available = true;
        }
    true
}

fn pwes1(line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
    line.skip();
    let clock = info.clock;
    if let Some(i) = rc_int(line) {
        info.settings.provide_mac_cready(i as f64 / 10., clock);
    }
    info.switch_state.flight_mode = FLIGHT_UNKNOWN;
    if let Some(i) = rc_int(line) {
        if i == 0 {
            info.switch_state.flight_mode = FLIGHT_CIRCLING;
        } else if i == 1 {
            info.switch_state.flight_mode = FLIGHT_CRUISE;
        }
    }
    line.skip_n(3);
    if let Some(i) = rc_int(line) {
        info.settings.provide_wing_loading(i as f64 / 10., clock);
    }
    if let Some(i) = rc_int(line) {
        info.settings.provide_bugs(100i32.wrapping_sub(i) as f64 / 100., clock);
    }
    true
}

impl Device for WesterboerDevice {
    fn parse_nmea(&mut self, string: &[u8], info: &mut NmeaInfo) -> bool {
        if !verify_nmea_checksum(string) {
            return false;
        }
        let mut line = NmeaInputLine::new(string);
        let t = line.read_view();
        if t == b"$PWES0" {
            pwes0(&mut line, info)
        } else if t == b"$PWES1" {
            pwes1(&mut line, info)
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn satz(rumpf: &str) -> Vec<u8> {
        let sum = rumpf.bytes().fold(0u8, |a, b| a ^ b);
        format!("${rumpf}*{sum:02X}").into_bytes()
    }

    /// Westerboer.cpp:113 `100 - i` laeuft im arm64-Original um (Wert ausserhalb 0.5..1, also abgelehnt).
    #[test]
    fn pwes1_bugs_ueberlauf_laeuft_um() {
        let lies = |i: &str| {
            let mut info = NmeaInfo::zeroed();
            info.clock = basis_core::TimeStamp::new(100.);
            assert!(WesterboerDevice.parse_nmea(&satz(&format!("PWES1,x,10,0,a,b,c,300,{i}")), &mut info));
            info.settings.bugs_available.is_valid().then_some(info.settings.bugs)
        };
        // Gegenprobe: ein gueltiger Wert kommt an.
        assert_eq!(lies("10"), Some(0.9));
        for i in ["-2147483648", "-2147483549", "2147483647"] {
            assert_eq!(lies(i), None, "{i}");
        }
    }
}
