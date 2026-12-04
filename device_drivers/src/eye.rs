// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/Eye.cpp (ParseNMEA, PEYA, PEYI, ReadAcceleration).
use crate::util::*;
use crate::Device;
use basis_core::atmosphere::pressure::AtmosphericPressure;
use basis_core::atmosphere::temperature::Temperature;
use basis_core::units::system::to_sys_unit;
use basis_core::Unit;
use geo_core::SpeedVector;
use math_core::util::space_diagonal;
use math_core::Angle;
use nmea::checksum::verify_nmea_checksum;
use nmea::ext::AccelerationState;
use nmea::info::NmeaInfo;
use nmea::input_line::NmeaInputLine;

pub struct EyeDevice;

fn peya(line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
    if let Some(v) = rc_f64(line) {
        info.provide_static_pressure(AtmosphericPressure::hecto_pascal(v));
    }
    if let Some(v) = rc_f64(line) {
        info.provide_pitot_pressure(AtmosphericPressure::hecto_pascal(v));
    }
    if let Some(v) = rc_f64(line) {
        info.provide_pressure_altitude(v);
    }
    if let Some(v) = rc_f64(line) {
        let clock = info.clock;
        info.settings.provide_qnh(AtmosphericPressure::hecto_pascal(v), clock);
    }
    let mut wind = SpeedVector::new(Angle::zero(), 0.0);
    if line.read_speed_vector_kph(&mut wind) {
        info.provide_external_wind(wind);
    }
    if let Some(v) = rc_f64(line) {
        info.provide_true_airspeed(to_sys_unit(v, Unit::KilometerPerHour));
    }
    if let Some(v) = rc_f64(line) {
        info.provide_noncomp_vario(v);
    }
    if let Some(v) = rc_f64(line) {
        info.temperature = Temperature::from_celsius(v);
        info.temperature_available = true;
    }
    if let Some(v) = rc_f64(line) {
        info.humidity = v;
        info.humidity_available = true;
    }
    true
}

fn read_acceleration(line: &mut NmeaInputLine, value_r: &mut AccelerationState) -> bool {
    let x = rc_f64(line);
    let y = rc_f64(line);
    let z = rc_f64(line);
    match (x, y, z) {
        (Some(x), Some(y), Some(z)) => {
            value_r.provide_g_load(space_diagonal(x, y, z), true);
            true
        }
        _ => false,
    }
}

fn peyi(line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
    if let Some(v) = rc_f64(line) {
        info.attitude.bank_angle_available.update(info.clock);
        info.attitude.bank_angle = Angle::degrees(v);
    }
    if let Some(v) = rc_f64(line) {
        info.attitude.pitch_angle_available.update(info.clock);
        info.attitude.pitch_angle = Angle::degrees(v);
    }
    line.skip_n(3);
    read_acceleration(line, &mut info.acceleration);
    line.skip();
    let mut heading = Angle::zero();
    if line.read_bearing(&mut heading) {
        info.attitude.heading = heading;
        info.attitude.heading_available.update(info.clock);
    }
    true
}

impl Device for EyeDevice {
    fn parse_nmea(&mut self, string: &[u8], info: &mut NmeaInfo) -> bool {
        if !verify_nmea_checksum(string) {
            return false;
        }
        let mut line = NmeaInputLine::new(string);
        let t = line.read_view();
        if t == b"$PEYA" {
            peya(&mut line, info)
        } else if t == b"$PEYI" {
            peyi(&mut line, info)
        } else {
            false
        }
    }
}
