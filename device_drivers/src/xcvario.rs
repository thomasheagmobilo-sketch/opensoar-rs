// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/XCVario.cpp (ParseNMEA, PXCV, XCV). Senden (Put*), EnableNMEA, OnSysTicker und
//! LinkTimeout sind nicht übersetzt; der Zustand protocol_version wird nur über "!xcv,version,N" gesetzt.
use crate::b50::clamp;
use crate::util::*;
use crate::Device;
use basis_core::atmosphere::pressure::AtmosphericPressure;
use basis_core::atmosphere::temperature::Temperature;
use math_core::util::space_diagonal;
use math_core::Angle;
use nmea::checksum::verify_nmea_checksum;
use nmea::ext::{FLIGHT_CIRCLING, FLIGHT_CRUISE};
use nmea::info::NmeaInfo;
use nmea::input_line::NmeaInputLine;

const XCV_VERSION_UNKNOWN: u32 = 0;
const XCV_VERSION_1: u32 = 1;
const XCV_VERSION_2: u32 = 2;

pub struct XvcDevice {
    protocol_version: u32,
}

impl XvcDevice {
    #[allow(clippy::new_without_default)] // API 1:1 zu C++-Konstruktor
    pub fn new() -> Self {
        Self { protocol_version: XCV_VERSION_UNKNOWN }
    }

    fn pxcv(&mut self, line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
        let clock = info.clock;
        if let Some(v) = rc_f64(line) {
            info.provide_total_energy_vario(v);
        }
        if let Some(v) = rc_f64(line) {
            info.settings.provide_mac_cready(v, clock);
        }
        if let Some(v) = rc_f64(line) {
            info.settings.provide_bugs(1. - clamp(v, 0., 30.) / 100., clock);
        }
        if self.protocol_version == XCV_VERSION_1 {
            if let Some(b) = rc_f64(line) {
                info.settings.provide_ballast_overload(b, clock);
            }
        } else {
            line.read_int(-1);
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
        if let Some(v) = rc_f64(line) {
            info.settings.provide_qnh(AtmosphericPressure::hecto_pascal(v), clock);
        }
        if let Some(v) = rc_f64(line) {
            info.provide_static_pressure(AtmosphericPressure::hecto_pascal(v));
        }
        if let Some(v) = rc_f64(line) {
            info.provide_dynamic_pressure(AtmosphericPressure::pascal(v));
        }
        if let Some(v) = rc_f64(line) {
            info.attitude.bank_angle_available.update(clock);
            info.attitude.bank_angle = Angle::degrees(v);
        }
        if let Some(v) = rc_f64(line) {
            info.attitude.pitch_angle_available.update(clock);
            info.attitude.pitch_angle = Angle::degrees(v);
        }
        if let Some(x) = rc_f64(line)
            && let Some(y) = rc_f64(line)
                && let Some(z) = rc_f64(line) {
                    info.acceleration.provide_g_load(space_diagonal(x, y, z), true);
                }
        true
    }

    fn xcv(&mut self, line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
        let topic = line.read_view();
        if topic == b"bal-water" {
            if let Some(v) = rc_f64(line) {
                let clock = info.clock;
                info.settings.provide_ballast_litres(v, clock);
            }
        } else if topic == b"version"
            && let Some(v) = rc_uint(line) {
                self.protocol_version = v.min(XCV_VERSION_2);
            }
        true
    }
}

impl Device for XvcDevice {
    fn parse_nmea(&mut self, string: &[u8], info: &mut NmeaInfo) -> bool {
        if !verify_nmea_checksum(string) {
            return false;
        }
        let mut line = NmeaInputLine::new(string);
        let t = line.read_view();
        if t == b"$PXCV" {
            if self.protocol_version != XCV_VERSION_UNKNOWN {
                return self.pxcv(&mut line, info);
            }
            true
        } else if t == b"!xcv" {
            self.xcv(&mut line, info)
        } else {
            false
        }
    }
}
