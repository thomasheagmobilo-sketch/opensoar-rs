// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/FlymasterF1.cpp (ParseNMEA/VARIO). EnableNMEA (Senden) nicht übersetzt.
use crate::util::*;
use crate::Device;
use basis_core::atmosphere::pressure::AtmosphericPressure;
use basis_core::atmosphere::temperature::Temperature;
use nmea::checksum::verify_nmea_checksum;
use nmea::info::NmeaInfo;
use nmea::input_line::NmeaInputLine;

pub struct FlymasterF1Device;

fn vario(line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
    if let Some(v) = rc_f64(line) {
        info.provide_static_pressure(AtmosphericPressure::hecto_pascal(v));
    }
    if let Some(v) = rc_f64(line) {
        info.provide_total_energy_vario(v / 10.);
    }
    let mut ok = false;
    let mut voltage = [0f64; 2];
    let mut battery_bank = 0u32;
    if let Some(v0) = rc_f64(line) {
        voltage[0] = v0;
        if let Some(v1) = rc_f64(line) {
            voltage[1] = v1;
            if let Some(b) = rc_uint(line) {
                battery_bank = b;
                ok = battery_bank != 0 && battery_bank <= 2;
            }
        }
    }
    if ok {
        info.voltage = voltage[(battery_bank - 1) as usize];
        info.voltage_available.update(info.clock);
    }
    if let Some(v) = rc_f64(line) {
        info.temperature = Temperature::from_celsius(v);
        info.temperature_available = true;
    }
    true
}

impl Device for FlymasterF1Device {
    fn parse_nmea(&mut self, string: &[u8], info: &mut NmeaInfo) -> bool {
        if !verify_nmea_checksum(string) {
            return false;
        }
        let mut line = NmeaInputLine::new(string);
        let t = line.read_view();
        if t == b"$VARIO" {
            vario(&mut line, info)
        } else {
            false
        }
    }
}
