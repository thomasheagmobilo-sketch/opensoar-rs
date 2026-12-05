// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/FLARM/StaticParser.cpp (ohne Message::AddMessage: nur UI).
use crate::c_parse::strtol;
use crate::flarm::{FlarmError, FlarmStatus, FlarmVersion, TrafficList};
use crate::input_line::NmeaInputLine;
use basis_core::{RoughAltitude, RoughAngle, RoughSpeed, TimeStamp};
use math_core::Angle;

pub fn parse_pflae(line: &mut NmeaInputLine, error: &mut FlarmError, clock: TimeStamp) {
    let t = line.read_view();
    if t != b"A" {
        return;
    }
    error.severity = line.read_int(0) as u8;
    error.code = line.read_hex(0) as u16;
    // Message::AddMessage ist nur UI (NICHT ÜBERSETZT)
    error.available.update(clock);
}

pub fn parse_pflav(line: &mut NmeaInputLine, version: &mut FlarmVersion, clock: TimeStamp) {
    let t = line.read_view();
    if t != b"A" {
        return;
    }
    let v = line.read_view();
    version.hardware_version.set(&v);
    version.hardware_version.clean_ascii();
    let v = line.read_view();
    version.software_version.set(&v);
    version.software_version.clean_ascii();
    let v = line.read_view();
    version.obstacle_version.set(&v);
    version.obstacle_version.clean_ascii();
    version.available.update(clock);
}

pub fn parse_pflau(line: &mut NmeaInputLine, flarm: &mut FlarmStatus, clock: TimeStamp) {
    flarm.available.update(clock);
    flarm.rx = line.read_int(0) as u16;
    flarm.tx = line.read_bool(false);
    flarm.gps = line.read_int(0) as u8;
    line.skip();
    flarm.alarm_level = line.read_int(0) as u8;
}

#[allow(clippy::field_reassign_with_default)] // Ablauf wie C++
pub fn parse_pflaa(line: &mut NmeaInputLine, flarm: &mut TrafficList, clock: TimeStamp) {
    flarm.modified.update(clock);

    let mut traffic = crate::flarm::FlarmTraffic::default();
    traffic.alarm_level = line.read_int(0) as u8;

    let mut value = 0.0;
    let mut stealth = false;

    if !line.read_checked_f64(&mut value) {
        return;
    }
    traffic.relative_north = value;
    if !line.read_checked_f64(&mut value) {
        return;
    }
    traffic.relative_east = value;
    if !line.read_checked_f64(&mut value) {
        return;
    }
    traffic.relative_altitude = RoughAltitude::from_double(value);

    line.skip();

    let id_string = line.read_str(16);
    let mut buf = id_string.clone();
    buf.push(0);
    traffic.id = strtol(&buf, 0, 16).0 as u32;

    let mut track = Angle::zero();
    traffic.track_received = line.read_bearing(&mut track);
    if !traffic.track_received {
        stealth = true;
        traffic.track = RoughAngle::new(Angle::zero());
    } else {
        traffic.track = RoughAngle::new(track);
    }

    traffic.turn_rate_received = line.read_checked_f64(&mut value);
    if !traffic.turn_rate_received {
        traffic.turn_rate = 0.0;
    } else {
        traffic.turn_rate = value;
    }

    traffic.speed_received = line.read_checked_f64(&mut value);
    if !traffic.speed_received {
        stealth = true;
        traffic.speed = RoughSpeed::new(0.0);
    } else {
        traffic.speed = RoughSpeed::new(value);
    }

    traffic.climb_rate_received = line.read_checked_f64(&mut value);
    if !traffic.climb_rate_received {
        stealth = true;
        traffic.climb_rate = 0.0;
    } else {
        traffic.climb_rate = value;
    }

    traffic.stealth = stealth;

    let type_ = line.read_hex(0);
    if type_ > 15 || type_ == 14 {
        traffic.type_ = 0;
    } else {
        traffic.type_ = type_ as u8;
    }

    let slot = match flarm.find_traffic(traffic.id) {
        Some(s) => s,
        None => {
            let s = match flarm.allocate_traffic() {
                Some(s) => s,
                None => return,
            };
            flarm.array[s].clear();
            flarm.array[s].id = traffic.id;
            flarm.new_traffic.update(clock);
            s
        }
    };
    flarm.array[slot].valid.update(clock);
    flarm.array[slot].update(&traffic);
}
