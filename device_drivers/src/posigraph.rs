// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/PosiGraph.cpp: nur der $GPWIN-Teil von ParseNMEA.
//! NICHT ÜBERSETZT: der Rückfall auf LXDevice::ParseNMEA (LX-Treiber, eigene Welle); dort gibt dieser
//! Nachbau `false` zurück. Der Differenztest erzeugt daher nur $GPWIN-Sätze.
use crate::util::*;
use crate::Device;
use nmea::info::NmeaInfo;
use nmea::input_line::NmeaInputLine;

pub struct PgDevice;

fn gpwin(line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
    line.skip_n(2);
    if let Some(v) = rc_f64(line) {
        info.provide_pressure_altitude(v / 10.);
    }
    false
}

impl Device for PgDevice {
    fn parse_nmea(&mut self, string: &[u8], info: &mut NmeaInfo) -> bool {
        let mut line = NmeaInputLine::new(string);
        let t = line.read_view();
        if t == b"$GPWIN" {
            gpwin(&mut line, info)
        } else {
            false
        }
    }
}
