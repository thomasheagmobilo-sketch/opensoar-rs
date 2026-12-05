// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/CProbe.cpp (ParseNMEA, kein Prüfsummentest im Original).
use crate::util::*;
use crate::Device;
use basis_core::atmosphere::pressure::AtmosphericPressure;
use basis_core::atmosphere::temperature::Temperature;
use math_core::util::{space_diagonal, square};
use math_core::Angle;
use nmea::info::NmeaInfo;
use nmea::input_line::NmeaInputLine;

pub struct CProbeDevice;

#[allow(clippy::manual_range_contains)] // bitgleich zu C++: NaN-Verhalten von x<a||x>b
#[allow(clippy::needless_range_loop)] // bitgleich zu C++: Indexschleife wie Original
fn parse_data(line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
    let mut q_raw = [0u32; 4];
    let mut q_available = true;
    for i in 0..4 {
        match rh(line) {
            Some(v) => q_raw[i] = v,
            None => q_available = false,
        }
    }
    if q_available {
        let mut q = [0f64; 4];
        for i in 0..4 {
            q[i] = (q_raw[i] as i16) as f64 / 1000.;
        }
        let sin_pitch = -2. * (q[0] * q[2] - q[3] * q[1]);
        if sin_pitch <= 1. && sin_pitch >= -1. {
            info.attitude.pitch_angle_available.update(info.clock);
            info.attitude.pitch_angle = Angle::asin(sin_pitch);
            let heading = Angle::half_circle()
                + Angle::from_xy(
                    square(q[3]) - square(q[0]) - square(q[1]) + square(q[2]),
                    2. * (q[1] * q[2] + q[3] * q[0]),
                );
            info.attitude.heading_available.update(info.clock);
            info.attitude.heading = heading;
            let roll = Angle::from_xy(
                square(q[3]) + square(q[0]) - square(q[1]) - square(q[2]),
                2. * (q[0] * q[1] + q[3] * q[2]),
            );
            info.attitude.bank_angle_available.update(info.clock);
            info.attitude.bank_angle = roll;
        }
    }

    let mut a_raw = [0u32; 3];
    let mut a_available = true;
    for i in 0..3 {
        match rh(line) {
            Some(v) => a_raw[i] = v,
            None => a_available = false,
        }
    }
    if a_available {
        let a = [
            (a_raw[0] as i16) as f64 / 1000.,
            (a_raw[1] as i16) as f64 / 1000.,
            (a_raw[2] as i16) as f64 / 1000.,
        ];
        info.acceleration.provide_g_load(space_diagonal(a[0], a[1], a[2]), true);
    }

    if let Some(t) = rh(line) {
        info.temperature_available = true;
        info.temperature = Temperature::from_celsius((t as i16) as f64 / 10.);
    }
    if let Some(h) = rh(line) {
        info.humidity_available = true;
        info.humidity = (h as i16) as f64 / 10.;
    }
    if let Some(b) = rh(line) {
        info.battery_level_available.update(info.clock);
        info.battery_level = (b as i16) as f64;
    }
    if let Some(d) = rh(line) {
        let dp = (d as i16) as f64 / 10.;
        info.provide_dynamic_pressure(AtmosphericPressure::pascal(dp));
    }
    true
}

impl Device for CProbeDevice {
    fn parse_nmea(&mut self, string: &[u8], info: &mut NmeaInfo) -> bool {
        let mut line = NmeaInputLine::new(string);
        let t = line.read_view();
        if t != b"$PCPROBE" {
            return false;
        }
        let t = line.read_view();
        if t == b"T" {
            parse_data(&mut line, info)
        } else {
            false
        }
    }
}
