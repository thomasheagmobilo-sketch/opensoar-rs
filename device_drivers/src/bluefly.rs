// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/BlueFly/Parser.cpp (ParseNMEA, PRS, BAT, BFV, BST, SET).
//! Die Einstellungstabelle (BFV/BST/SET) wird nur als Zustand geführt und wirkt nicht auf NMEAInfo;
//! die Zuordnung `settings.Parse(token, value)` auf Einstellungsfelder ist NICHT ÜBERSETZT.
//! NICHT ÜBERSETZT: Senden/Port-I/O (Settings.cpp, Misc.cpp), Mutex/Condition.
use crate::util::*;
use crate::Device;
use basis_core::atmosphere::pressure::AtmosphericPressure;
use math_core::kalman_filter_1d::KalmanFilter1d;
use nmea::c_parse::strtoul;
use nmea::info::NmeaInfo;

pub struct BlueFlyDevice {
    kalman_filter: KalmanFilter1d,
    version: u64,
    settings_keys: Option<Vec<u8>>,
    settings: Vec<(Vec<u8>, u64)>,
}

impl BlueFlyDevice {
    #[allow(clippy::new_without_default)] // API 1:1 zu C++-Konstruktor
    pub fn new() -> Self {
        let mut kalman_filter = KalmanFilter1d::new(1.0);
        kalman_filter.set_acceleration_variance(0.3);
        Self { kalman_filter, version: 0, settings_keys: None, settings: Vec::new() }
    }
}

fn compute_noncomp_vario(pressure: f64, d_pressure: f64) -> f64 {
    const FACTOR: f64 = -2260.389548275485;
    const EXPONENT: f64 = -0.8097374740609689;
    FACTOR * pressure.powf(EXPONENT) * d_pressure
}

fn parse_ulong(content: &[u8], pos: &mut usize) -> Option<u64> {
    let (v, end) = strtoul(content, *pos, 10);
    if end == *pos {
        return None;
    }
    *pos = end;
    Some(v)
}

impl BlueFlyDevice {
    fn parse_bat(&mut self, content: &[u8], info: &mut NmeaInfo) -> bool {
        let Some(v) = strtol16(content) else { return true };
        let mv = v as i32;
        if mv > 3900 {
            info.battery_level = 70.0 + (mv - 3900) as f64 / 10.;
        } else if mv > 3700 {
            info.battery_level = 4.0 + (mv - 3700) as f64 / 3.;
        } else if mv > 3600 {
            info.battery_level = 0.04 * (mv - 3600) as f64;
        } else {
            info.battery_level = 0.0;
        }
        if info.battery_level > 100.0 {
            info.battery_level = 100.0;
        }
        info.battery_level_available.update(info.clock);
        true
    }

    fn parse_prs(&mut self, content: &[u8], info: &mut NmeaInfo) -> bool {
        if let Some(value) = strtol16(content) {
            let pressure = AtmosphericPressure::pascal(value as f64);
            self.kalman_filter.update(pressure.get_hecto_pascal(), 0.25, 0.02);
            info.provide_noncomp_vario(compute_noncomp_vario(
                self.kalman_filter.get_x_abs(),
                self.kalman_filter.get_x_vel(),
            ));
            info.provide_static_pressure(AtmosphericPressure::hecto_pascal(self.kalman_filter.get_x_abs()));
        }
        true
    }

    fn parse_bfv(&mut self, content: &[u8]) -> bool {
        let mut pos = 0;
        if let Some(v) = parse_ulong(content, &mut pos) {
            self.version = v;
        }
        true
    }

    fn parse_bst(&mut self, content: &[u8]) -> bool {
        self.settings_keys = Some(content.to_vec());
        true
    }

    fn parse_set(&mut self, content: &[u8]) -> bool {
        if self.version == 0 || self.settings_keys.is_none() {
            return true;
        }
        let mut pos = 0;
        if parse_ulong(content, &mut pos).is_none() {
            return true;
        }
        let keys = self.settings_keys.clone().unwrap();
        for token in keys.split(|&c| c == b' ') {
            let Some(v) = parse_ulong(content, &mut pos) else { break };
            self.settings.push((token.to_vec(), v));
        }
        true
    }
}

impl Device for BlueFlyDevice {
    fn parse_nmea(&mut self, string: &[u8], info: &mut NmeaInfo) -> bool {
        let line = match string.iter().position(|&c| c == 0) {
            Some(p) => &string[..p],
            None => string,
        };
        if line.starts_with(b"PRS ") {
            self.parse_prs(&line[4..], info)
        } else if line.starts_with(b"BAT ") {
            self.parse_bat(&line[4..], info)
        } else if line.starts_with(b"BFV ") {
            self.parse_bfv(&line[4..])
        } else if line.starts_with(b"BST ") {
            self.parse_bst(&line[4..])
        } else if line.starts_with(b"SET ") {
            self.parse_set(&line[4..])
        } else {
            false
        }
    }
}
