// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/ILEC.cpp (ParseNMEA/PDA1).
use crate::util::*;
use crate::Device;
use geo_core::SpeedVector;
use math_core::Angle;
use nmea::checksum::verify_nmea_checksum;
use nmea::info::NmeaInfo;
use nmea::input_line::NmeaInputLine;

pub struct IlecDevice;

fn parse_pda1(line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
    if let Some(a) = rc_int(line) {
        info.provide_baro_altitude_true(a as f64);
    }
    if let Some(v) = rc_f64(line) {
        info.provide_total_energy_vario(v);
    }
    let mut wind = SpeedVector::new(Angle::zero(), 0.);
    if line.read_speed_vector_kph(&mut wind) {
        info.provide_external_wind(wind);
    }
    true
}

impl Device for IlecDevice {
    fn parse_nmea(&mut self, string: &[u8], info: &mut NmeaInfo) -> bool {
        if !verify_nmea_checksum(string) {
            return false;
        }
        let mut line = NmeaInputLine::new(string);
        let t = line.read_view();
        if t == b"$PILC" {
            let t = line.read_view();
            if t == b"PDA1" {
                parse_pda1(&mut line, info)
            } else {
                false
            }
        } else {
            false
        }
    }
}
