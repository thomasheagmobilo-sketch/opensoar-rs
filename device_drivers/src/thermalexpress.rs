// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/ThermalExpress/Driver.cpp (ParseNMEA/ParseTXP, kein Prüfsummentest im Original).
use crate::util::*;
use crate::Device;
use nmea::info::NmeaInfo;
use nmea::input_line::NmeaInputLine;

pub struct ThermalExpressDevice;

#[allow(clippy::manual_range_contains)] // bitgleich zu C++: NaN-Verhalten von x<a||x>b
fn parse_txp(line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
    if let Some(altitude) = rc_f64(line)
        && altitude >= -10000. && altitude <= 10000. {
            info.provide_baro_altitude_true(altitude);
        }
    if let Some(vario) = rc_f64(line)
        && vario >= -5000. && vario <= 5000. {
            info.provide_total_energy_vario(vario / 100.);
        }
    true
}

impl Device for ThermalExpressDevice {
    fn parse_nmea(&mut self, string: &[u8], info: &mut NmeaInfo) -> bool {
        let mut line = NmeaInputLine::new(string);
        let t = line.read_view();
        if t == b"$TXP" {
            parse_txp(&mut line, info)
        } else {
            false
        }
    }
}
