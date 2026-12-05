// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/Larus.cpp (ParseNMEA: PLARA/B/D/V/W/S, HCHDT). Senden (Put*, SendCmd) nicht übersetzt.
use crate::util::*;
use crate::Device;
use basis_core::atmosphere::pressure::AtmosphericPressure;
use basis_core::atmosphere::temperature::Temperature;
use basis_core::units::system::to_sys_unit;
use basis_core::Unit;
use geo_core::SpeedVector;
use math_core::Angle;
use nmea::checksum::verify_nmea_checksum;
use nmea::ext::{FLIGHT_CIRCLING, FLIGHT_CRUISE};
use nmea::info::NmeaInfo;
use nmea::input_line::NmeaInputLine;

pub struct LarusDevice;

/// Larus.cpp ReadBearing: nicht-negativer Winkel in Grad.
#[allow(clippy::manual_range_contains)] // bitgleich zu C++: NaN-Verhalten von x<a||x>b
fn read_bearing(line: &mut NmeaInputLine, value_r: &mut Angle) -> bool {
    let Some(value) = rc_f64(line) else { return false };
    if value < 0. || value > 360. {
        return false;
    }
    *value_r = Angle::degrees(value).as_bearing();
    true
}

#[allow(clippy::manual_range_contains)] // bitgleich zu C++: NaN-Verhalten von x<a||x>b
fn hchdt(line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
    if let Some(value) = rc_f64(line)
        && value >= 0. && value <= 360. {
            return match line.read_one_char() {
                b'T' => {
                    info.attitude.heading = Angle::degrees(value);
                    info.attitude.heading_available.update(info.clock);
                    true
                }
                _ => false,
            };
        }
    false
}

#[allow(clippy::manual_range_contains)] // bitgleich zu C++: NaN-Verhalten von x<a||x>b
fn plara(line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
    if let Some(v) = rc_f64(line)
        && v >= -180. && v <= 180. {
            info.attitude.bank_angle = Angle::degrees(v);
            info.attitude.bank_angle_available.update(info.clock);
        }
    if let Some(v) = rc_f64(line)
        && v >= -90. && v <= 90. {
            info.attitude.pitch_angle = Angle::degrees(v);
            info.attitude.pitch_angle_available.update(info.clock);
        }
    if let Some(v) = rc_f64(line)
        && v >= 0. && v <= 360. {
            info.attitude.heading = Angle::degrees(v);
            info.attitude.heading_available.update(info.clock);
        }
    true
}

#[allow(clippy::manual_range_contains)] // bitgleich zu C++: NaN-Verhalten von x<a||x>b
fn plarb(line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
    if let Some(v) = rc_f64(line)
        && v >= 0. && v <= 25. {
            info.voltage = v;
            info.voltage_available.update(info.clock);
        }
    let t = rc_f64(line);
    info.temperature_available = t.is_some();
    if let Some(v) = t {
        info.temperature = Temperature::from_celsius(v);
    }
    true
}

fn plarv(line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
    if let Some(v) = rc_f64(line) {
        info.provide_total_energy_vario(to_sys_unit(v, Unit::MeterPerSecond));
    }
    line.skip();
    let altitude_o = rc_f64(line);
    let mut altitude = 0.;
    if let Some(a) = altitude_o {
        altitude = to_sys_unit(a, Unit::Meter);
        info.provide_pressure_altitude(altitude);
    }
    if let Some(v) = rc_f64(line) {
        if altitude_o.is_some() {
            info.provide_true_airspeed_with_altitude(to_sys_unit(v, Unit::KilometerPerHour), altitude);
        } else {
            info.provide_true_airspeed(to_sys_unit(v, Unit::KilometerPerHour));
        }
    }
    if let Some(v) = rc_f64(line) {
        info.acceleration.provide_g_load(v, true);
    }
    true
}

fn plarw(line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
    let mut wind = SpeedVector::new(Angle::zero(), 0.);
    if !read_bearing(line, &mut wind.bearing) {
        return false;
    }
    let Some(windspeed) = rc_f64(line) else { return false };
    wind.norm = to_sys_unit(windspeed, Unit::KilometerPerHour);
    match line.read_one_char() {
        b'A' => info.provide_external_wind(wind),
        b'I' => info.provide_external_instantaneous_wind(wind),
        _ => return false,
    }
    true
}

fn plars(line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
    if line.read_one_char() == b'L' {
        let field = line.read_view();
        let clock = info.clock;
        if field == b"MC" {
            if let Some(v) = rc_f64(line) {
                return info.settings.provide_mac_cready(v, clock);
            }
        } else if field == b"BUGS" {
            if let Some(v) = rc_f64(line) {
                return info.settings.provide_bugs(1.0 - v / 100.0, clock);
            }
        } else if field == b"BAL" {
            if let Some(v) = rc_f64(line) {
                return info.settings.provide_ballast_fraction(v, clock);
            }
        } else if field == b"QNH" {
            if let Some(v) = rc_f64(line) {
                return info.settings.provide_qnh(AtmosphericPressure::hecto_pascal(v), clock);
            }
        } else if field == b"CIR"
            && let Some(v) = rc_int(line) {
                info.switch_state.flight_mode = if v == 1 { FLIGHT_CIRCLING } else { FLIGHT_CRUISE };
                return true;
            }
    }
    false
}

impl Device for LarusDevice {
    fn parse_nmea(&mut self, string: &[u8], info: &mut NmeaInfo) -> bool {
        if !verify_nmea_checksum(string) {
            return false;
        }
        let mut line = NmeaInputLine::new(string);
        let t = line.read_view();
        if t.starts_with(b"$PLAR") {
            // type[5]: bei genau "$PLAR" liest C++ das Zeichen hinter dem Feld (Trenner/NUL) -> default
            match t.get(5).copied().unwrap_or(0) {
                b'A' => return plara(&mut line, info),
                b'B' => return plarb(&mut line, info),
                b'D' => return true, // PLARD: Luftdichte wird von OpenSoar nicht übernommen
                b'V' => return plarv(&mut line, info),
                b'W' => return plarw(&mut line, info),
                b'S' => return plars(&mut line, info),
                _ => {}
            }
        } else if t == b"$HCHDT" {
            return hchdt(&mut line, info);
        }
        false
    }
}
