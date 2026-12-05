// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Waypoint/CupWriter.cpp (Ausgabe in einen Byte-Vektor statt BufferedOutputStream)

use engine_trace_wp::waypoint::{Waypoint, WaypointOrigin, WaypointType, Waypoints};
use math_core::Angle;

fn write_angle_dmm(w: &mut Vec<u8>, angle: Angle, is_latitude: bool) {
    let dmm = angle.to_dmm();
    let width = if is_latitude { 2 } else { 3 };
    let hemi = if is_latitude {
        if dmm.positive { 'N' } else { 'S' }
    } else if dmm.positive {
        'E'
    } else {
        'W'
    };
    w.extend_from_slice(
        format!("{:0width$}{:02}.{:03}{}", dmm.degrees, dmm.minutes, dmm.decimal_minutes, hemi, width = width)
            .as_bytes(),
    );
}

fn write_altitude(w: &mut Vec<u8>, altitude: f64) {
    w.extend_from_slice(format!("{}M", altitude as i32).as_bytes());
}

/// Freitextfelder ohne Anführungszeichen, CR und LF
fn write_cup_string(w: &mut Vec<u8>, value: &str) {
    for &ch in value.as_bytes() {
        if ch != b'"' && ch != b'\r' && ch != b'\n' {
            w.push(ch);
        }
    }
}

fn get_see_you_flags(wp: &Waypoint) -> &'static str {
    use WaypointType::*;
    match wp.type_ {
        Normal => "1",
        Outlanding => "3",
        Airfield => {
            if wp.flags.home {
                "4"
            } else {
                "2"
            }
        }
        MountainPass => "6",
        MountainTop => "7",
        Obstacle => "8",
        Vor => "9",
        Ndb => "10",
        Tower => "11",
        Dam => "12",
        Tunnel => "13",
        Bridge => "14",
        Powerplant => "15",
        Castle => "16",
        Intersection => "17",
        Marker => "18",
        ReportingPoint => "19",
        PgTakeoff => "20",
        PgLanding => "21",
        ThermalHotspot => "",
    }
}

/// WriteCup(writer, wp)
pub fn write_cup(w: &mut Vec<u8>, wp: &Waypoint) {
    w.push(b'"');
    write_cup_string(w, &wp.name);
    w.push(b'"');
    w.push(b',');

    w.push(b'"');
    write_cup_string(w, &wp.shortname);
    w.push(b'"');
    w.push(b',');

    w.push(b',');

    write_angle_dmm(w, wp.location.latitude, true);
    w.push(b',');

    write_angle_dmm(w, wp.location.longitude, false);
    w.push(b',');

    if wp.has_elevation {
        write_altitude(w, wp.elevation);
    }
    w.push(b',');

    w.extend_from_slice(get_see_you_flags(wp).as_bytes());
    w.push(b',');

    let landable_type = wp.type_ == WaypointType::Airfield || wp.type_ == WaypointType::Outlanding;
    if landable_type && wp.runway.is_direction_defined() {
        w.extend_from_slice(format!("{:03}", wp.runway.get_direction_degrees()).as_bytes());
    }
    w.push(b',');

    if landable_type && wp.runway.is_length_defined() {
        w.extend_from_slice(format!("{:03}M", wp.runway.get_length()).as_bytes());
    }
    w.push(b',');

    if wp.radio_frequency.is_defined() {
        let freq = wp.radio_frequency.get_kilo_hertz();
        w.extend_from_slice(format!("\"{}.{:03}\"", freq / 1000, freq % 1000).as_bytes());
    }
    w.push(b',');

    w.push(b'"');
    write_cup_string(w, &wp.comment);
    w.push(b'"');
    w.push(b'\n');
}

/// WriteCup(writer, waypoints, origin)
pub fn write_cup_all(w: &mut Vec<u8>, waypoints: &Waypoints, origin: WaypointOrigin) {
    for i in waypoints.iter() {
        let wp = i.0.borrow();
        if wp.origin == origin {
            write_cup(w, &wp);
        }
    }
}
