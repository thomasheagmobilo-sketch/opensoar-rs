// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/AltairPro.cpp (ParseNMEA/PTFRS). Declare/Property-Zugriff (Senden) nicht übersetzt.
use crate::util::*;
use crate::Device;
use nmea::checksum::verify_nmea_checksum;
use nmea::info::NmeaInfo;
use nmea::input_line::NmeaInputLine;

pub struct AltairProDevice;

fn ptfrs(line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
    line.skip_n(8);
    if let Some(enl) = rc_uint(line) {
        info.engine_noise_level = enl;
        info.engine_noise_level_available.update(info.clock);
    }
    line.skip_n(7);
    if let Some(sv) = rc_uint(line) {
        if sv != 0 {
            info.voltage = sv as f64 / 1000.;
            info.voltage_available.update(info.clock);
        }
    }
    true
}

impl Device for AltairProDevice {
    fn parse_nmea(&mut self, string: &[u8], info: &mut NmeaInfo) -> bool {
        if !verify_nmea_checksum(string) {
            return false;
        }
        let mut line = NmeaInputLine::new(string);
        let t = line.read_view();
        if t == b"$PGRMZ" {
            let mut value = 0.0;
            if read_altitude(&mut line, &mut value) {
                info.provide_pressure_altitude(value);
            }
            true
        } else if t == b"$PTFRS" {
            ptfrs(&mut line, info)
        } else {
            false
        }
    }
}
