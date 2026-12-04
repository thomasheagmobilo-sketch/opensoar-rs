// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/Volkslogger/Parser.cpp, Internal.hpp, Register.cpp

use crate::port::*;
use crate::Device;
use nmea::checksum::verify_nmea_checksum;
use nmea::info::NmeaInfo;
use nmea::input_line::NmeaInputLine;

pub const VOLKSLOGGER_DRIVER_NAME: &str = "Volkslogger";

/// vl_PGCS1: liefert immer false.
fn vl_pgcs1(line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
    if line.read_int(1) != 1 {
        return false;
    }
    // Drucksensor
    line.skip();
    // vier Zeichen, hex, barometrische Höhe
    let mut u_altitude: u32 = 0;
    if line.read_hex_checked(&mut u_altitude) {
        let mut altitude = u_altitude as i32;
        if altitude > 60000 {
            // Höhe ist übergelaufen
            altitude -= 65535;
        }
        info.provide_pressure_altitude(altitude as f64);
    }
    false
}

pub struct VolksloggerDevice {
    pub bulkrate: u32,
}

/// VolksloggerCreateOnPort: bulk_baud_rate 0 -> baud_rate; mindestens 9600.
pub fn bulkrate_for(baud_rate: u32, bulk_baud_rate: u32) -> u32 {
    let mut bulkrate = if bulk_baud_rate == 0 { baud_rate } else { bulk_baud_rate };
    if bulkrate < 9600 {
        bulkrate = 9600;
    }
    bulkrate
}

impl VolksloggerDevice {
    pub fn new(bulkrate: u32) -> Self {
        Self { bulkrate }
    }

    pub fn declare(
        &mut self,
        port: &mut dyn Port,
        declaration: &crate::decl::Declaration,
        home: Option<&crate::decl::Waypoint>,
        env: &mut dyn Env,
    ) -> PResult<bool> {
        crate::vl_declare::declare(port, self.bulkrate, declaration, home, env)
    }

    pub fn read_flight_list(
        &mut self,
        port: &mut dyn Port,
        flight_list: &mut crate::decl::RecordedFlightList,
        env: &mut dyn Env,
    ) -> PResult<bool> {
        crate::vl_logger::read_flight_list(port, flight_list, env)
    }

    pub fn download_flight(
        &mut self,
        port: &mut dyn Port,
        flight: &crate::decl::RecordedFlightInfo,
        open_ok: bool,
        out: &mut Vec<u8>,
        env: &mut dyn Env,
    ) -> PResult<bool> {
        crate::vl_logger::download_flight(port, self.bulkrate, flight, open_ok, out, env)
    }
}

impl Device for VolksloggerDevice {
    fn parse_nmea(&mut self, string: &[u8], info: &mut NmeaInfo) -> bool {
        if !verify_nmea_checksum(string) {
            return false;
        }
        let mut line = NmeaInputLine::new(string);
        let t = line.read_view();
        if t == b"$PGCS" {
            vl_pgcs1(&mut line, info)
        } else {
            false
        }
    }
}
