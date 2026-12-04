// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/Leonardo.cpp (ParseNMEA, kein Prüfsummentest im Original).
use crate::util::*;
use crate::Device;
use basis_core::atmosphere::pressure::AtmosphericPressure;
use basis_core::atmosphere::temperature::Temperature;
use basis_core::units::system::to_sys_unit;
use basis_core::Unit;
use geo_core::SpeedVector;
use math_core::Angle;
use nmea::info::NmeaInfo;
use nmea::input_line::NmeaInputLine;

pub struct LeonardoDevice;

fn new_wind() -> SpeedVector {
    SpeedVector::new(Angle::zero(), 0.)
}

fn parse_c(line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
    if let Some(v) = rc_f64(line) {
        info.provide_baro_altitude_true(v);
    }
    if let Some(v) = rc_f64(line) {
        info.provide_total_energy_vario(v / 100.);
    }
    if let Some(v) = rc_f64(line) {
        info.provide_true_airspeed(to_sys_unit(v, Unit::KilometerPerHour));
    }
    if line.rest().is_empty() {
        return true;
    }
    if let Some(v) = rc_f64(line) {
        info.provide_netto_vario(v / 10.);
    }
    let oat = rc_f64(line);
    info.temperature_available = oat.is_some();
    if let Some(o) = oat {
        info.temperature = Temperature::from_celsius(o);
    }
    line.skip_n(5);
    let mut wind = new_wind();
    if line.read_swapped_speed_vector_kph(&mut wind) {
        info.provide_external_wind(wind);
    }
    true
}

fn parse_d(line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
    if let Some(v) = rc_f64(line) {
        info.provide_total_energy_vario(v / 10.);
    }
    if line.rest().is_empty() {
        return true;
    }
    if let Some(v) = rc_f64(line) {
        info.provide_static_pressure(AtmosphericPressure::pascal(v));
    }
    if let Some(v) = rc_f64(line) {
        info.provide_netto_vario(v / 10.);
    }
    if let Some(v) = rc_f64(line) {
        info.provide_true_airspeed(to_sys_unit(v, Unit::KilometerPerHour));
    }
    let oat = rc_f64(line);
    info.temperature_available = oat.is_some();
    if let Some(o) = oat {
        info.temperature = Temperature::from_celsius(o);
    }
    true
}

fn pdgftl1(line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
    if let Some(v) = rc_f64(line) {
        info.provide_pressure_altitude(v);
    }
    if let Some(v) = rc_f64(line) {
        info.provide_baro_altitude_true(v);
    }
    if let Some(v) = rc_f64(line) {
        info.provide_total_energy_vario(v / 100.);
    }
    if let Some(v) = rc_f64(line) {
        info.provide_netto_vario(v / 10.);
    }
    if let Some(v) = rc_f64(line) {
        info.provide_indicated_airspeed(to_sys_unit(v, Unit::KilometerPerHour));
    }
    line.skip();
    let mut wind = new_wind();
    if line.read_swapped_speed_vector_kph(&mut wind) {
        info.provide_external_wind(wind);
    }
    if let Some(v) = rc_f64(line) {
        info.voltage = v / 100.;
        info.voltage_available.update(info.clock);
    }
    true
}

impl Device for LeonardoDevice {
    fn parse_nmea(&mut self, string: &[u8], info: &mut NmeaInfo) -> bool {
        let mut line = NmeaInputLine::new(string);
        let t = line.read_view();
        if t == b"$C" || t == b"$c" {
            parse_c(&mut line, info)
        } else if t == b"$D" || t == b"$d" {
            parse_d(&mut line, info)
        } else if t == b"$PDGFTL1" || t == b"$PDGFTTL" {
            pdgftl1(&mut line, info)
        } else {
            false
        }
    }
}
