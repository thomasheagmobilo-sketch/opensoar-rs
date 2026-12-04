// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/LevilAHRS_G.cpp (ParseNMEA, kein Prüfsummentest im Original).
use crate::util::*;
use crate::Device;
use basis_core::units::system::to_sys_unit;
use basis_core::Unit;
use math_core::Angle;
use nmea::info::NmeaInfo;
use nmea::input_line::NmeaInputLine;

#[derive(Default)]
pub struct LevilDevice {
    error_reported: bool,
}

fn parse_rpyl(line: &mut NmeaInputLine, info: &mut NmeaInfo, error_reported: &mut bool) -> bool {
    let Some(roll) = rc_int(line) else { return false };
    let Some(pitch) = rc_int(line) else { return false };
    let Some(heading) = rc_int(line) else { return false };
    let Some(_sideslip) = rc_int(line) else { return false };
    let Some(_yawrate) = rc_int(line) else { return false };
    let Some(g) = rc_int(line) else { return false };
    let Some(errorcode) = rc_int(line) else { return false };
    if errorcode != 0 {
        if !*error_reported {
            add_message(b"Levil AHRS: hardware error !", None);
            *error_reported = true;
        }
    } else {
        *error_reported = false;
    }
    info.attitude.bank_angle_available.update(info.clock);
    info.attitude.bank_angle = Angle::degrees(roll as f64 / 10.);
    info.attitude.pitch_angle_available.update(info.clock);
    info.attitude.pitch_angle = Angle::degrees(pitch as f64 / 10.);
    info.attitude.heading_available.update(info.clock);
    info.attitude.heading = Angle::degrees(heading as f64 / 10.);
    info.acceleration.provide_g_load(g as f64 / 1000., true);
    true
}

fn parse_apenv1(line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
    let Some(ias) = rc_int(line) else { return false };
    let Some(altitude) = rc_int(line) else { return false };
    line.skip();
    line.skip();
    line.skip();
    let Some(_vs) = rc_int(line) else { return false };
    let sys_alt = to_sys_unit(altitude as f64, Unit::Feet);
    info.provide_pressure_altitude(sys_alt);
    info.provide_indicated_airspeed_with_altitude(to_sys_unit(ias as f64, Unit::Knots), sys_alt);
    true
}

impl Device for LevilDevice {
    fn parse_nmea(&mut self, string: &[u8], info: &mut NmeaInfo) -> bool {
        let mut line = NmeaInputLine::new(string);
        let t = line.read_view();
        if t == b"$RPYL" {
            parse_rpyl(&mut line, info, &mut self.error_reported)
        } else if t == b"$APENV1" {
            parse_apenv1(&mut line, info)
        } else {
            false
        }
    }
}
