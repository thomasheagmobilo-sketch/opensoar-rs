// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/AirControlDisplay.cpp (ParseNMEA/ParsePAAVS). Senden (PutQNH usw.) nicht übersetzt.
use crate::util::*;
use crate::Device;
use basis_core::atmosphere::pressure::AtmosphericPressure;
use engine_airspace::radio_frequency::RadioFrequency;
use nmea::checksum::verify_nmea_checksum;
use nmea::ext::{TransponderCode, TransponderModeKind};
use nmea::info::NmeaInfo;
use nmea::input_line::NmeaInputLine;

pub struct AcdDevice;

fn parse_paavs(line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
    let t = line.read_view();
    let clock = info.clock;
    if t == b"ALT" {
        if let Some(v) = rc_f64(line) {
            info.provide_pressure_altitude(v);
        }
        if let Some(v) = rc_f64(line) {
            info.provide_baro_altitude_true(v);
        }
        if let Some(v) = rc_f64(line) {
            info.settings.provide_qnh(AtmosphericPressure::pascal(v), clock);
        }
    } else if t == b"COM" {
        if let Some(v) = rc_f64(line) {
            info.settings.has_active_frequency.update(clock);
            info.settings.active_frequency = RadioFrequency::from_kilo_hertz(v as u32);
        }
        if let Some(v) = rc_f64(line) {
            info.settings.has_standby_frequency.update(clock);
            info.settings.standby_frequency = RadioFrequency::from_kilo_hertz(v as u32);
        }
        if let Some(volume) = rc_uint(line) {
            info.settings.provide_volume(volume, clock);
        }
    } else if t == b"XPDR" {
        if let Some(code_value) = rc_uint(line) {
            let buffer = format!("{:04}", code_value);
            let parsed = TransponderCode::parse(buffer.as_bytes());
            if !parsed.is_defined() {
                return false;
            }
            info.settings.transponder_code = parsed;
            info.settings.has_transponder_code.update(clock);
        }
        let active = rc_uint(line);
        let altitude_inhibit = rc_uint(line);
        line.skip();
        let spi = rc_uint(line);
        let allcalls = rc_uint(line);
        if let (Some(active), Some(alt_inh), Some(spi), Some(allc)) = (active, altitude_inhibit, spi, allcalls) {
            info.settings.transponder_mode.mode = if spi == 1 {
                TransponderModeKind::Ident
            } else if active == 0 {
                TransponderModeKind::Sby
            } else if allc == 1 {
                TransponderModeKind::Gnd
            } else if active == 1 && alt_inh == 1 {
                TransponderModeKind::On
            } else if active == 1 && alt_inh == 0 {
                TransponderModeKind::Alt
            } else {
                TransponderModeKind::Undefined
            };
            info.settings.has_transponder_mode.update(clock);
        }
    } else {
        return false;
    }
    true
}

impl Device for AcdDevice {
    fn parse_nmea(&mut self, string: &[u8], info: &mut NmeaInfo) -> bool {
        if !verify_nmea_checksum(string) {
            return false;
        }
        let mut line = NmeaInputLine::new(string);
        if line.read_compare(b"$PAAVS") {
            parse_paavs(&mut line, info)
        } else {
            false
        }
    }
}
