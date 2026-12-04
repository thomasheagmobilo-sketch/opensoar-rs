// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/EWMicroRecorder.cpp (ParseNMEA). EnableNMEA/Declare/Download (Senden) nicht übersetzt.
use crate::util::*;
use crate::Device;
use nmea::checksum::verify_nmea_checksum;
use nmea::info::NmeaInfo;
use nmea::input_line::NmeaInputLine;

pub struct EwMicroRecorderDevice;

impl Device for EwMicroRecorderDevice {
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
        } else {
            false
        }
    }
}
