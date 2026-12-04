// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/Condor.cpp (ParseNMEA; Condor und Condor3).
use crate::util::*;
use crate::Device;
use basis_core::units::system::to_sys_unit;
use basis_core::Unit;
use geo_core::SpeedVector;
use math_core::Angle;
use nmea::checksum::verify_nmea_checksum;
use nmea::info::NmeaInfo;
use nmea::input_line::NmeaInputLine;

pub struct CondorDevice {
    reciprocal_wind: bool,
}

impl CondorDevice {
    pub fn new(reciprocal: bool) -> Self {
        Self { reciprocal_wind: reciprocal }
    }
}

fn c_lxwp0(line: &mut NmeaInputLine, info: &mut NmeaInfo, reciprocal_wind: bool) -> bool {
    line.skip();
    let airspeed = rc_f64(line);
    if let Some(v) = rc_f64(line) {
        info.provide_baro_altitude_true(v);
    }
    if let Some(a) = airspeed {
        info.provide_true_airspeed(to_sys_unit(a, Unit::KilometerPerHour));
    }
    if let Some(v) = rc_f64(line) {
        info.provide_total_energy_vario(v);
    }
    line.skip_n(6);
    let mut wind = SpeedVector::new(Angle::zero(), 0.);
    if line.read_speed_vector_kph(&mut wind) {
        if reciprocal_wind {
            info.provide_external_wind(wind.reciprocal());
        } else {
            info.provide_external_wind(wind);
        }
    }
    true
}

impl Device for CondorDevice {
    fn parse_nmea(&mut self, string: &[u8], info: &mut NmeaInfo) -> bool {
        if !verify_nmea_checksum(string) {
            return false;
        }
        let mut line = NmeaInputLine::new(string);
        let t = line.read_view();
        if t == b"$LXWP0" {
            c_lxwp0(&mut line, info, self.reciprocal_wind)
        } else {
            false
        }
    }
}
