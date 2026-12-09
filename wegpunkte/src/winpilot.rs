// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Waypoint/WaypointReaderWinPilot.cpp

use crate::bytes::*;
use crate::factory::WaypointFactory;
use crate::reader_base::WaypointLineParser;
use crate::string_converter::{ConvertError, StringConverter};
use basis_core::units::{Unit, to_sys_unit};
use engine_trace_wp::waypoint::{Runway, Waypoint, WaypointType, Waypoints};
use geo_core::GeoPoint;
use math_core::Angle;

fn next_column<'a>(line: &mut &'a [u8]) -> &'a [u8] {
    let (value, rest) = split(line, b',');
    *line = rest;
    value
}

fn pow10(n: usize) -> f64 {
    // pow(10, n) für n <= 4 ist exakt
    let mut r = 1.0f64;
    for _ in 0..n {
        r *= 10.0;
    }
    r
}

fn parse_angle(src: &[u8], dest: &mut Angle, lat: bool) -> bool {
    let negative;
    if src.ends_with(if lat { b"S" } else { b"W" }) {
        negative = true;
    } else if !src.ends_with(if lat { b"N" } else { b"E" }) {
        return false;
    } else {
        negative = false;
    }
    let src = &src[..src.len() - 1];
    let (degrees_string, rest1) = split(src, b':');
    if degrees_string.is_empty() || rest1.len() < 5 {
        return false;
    }
    let degrees = match parse_unsigned(degrees_string) {
        Some(v) => v.min(if lat { 90 } else { 180 }),
        None => return false,
    };
    let minutes = match parse_unsigned(&rest1[..2]) {
        Some(v) => v,
        None => return false,
    };
    if minutes >= 60 {
        return false;
    }
    let seconds: f64;
    if rest1[2] == b'.' {
        let fraction_string = &rest1[3..];
        if fraction_string.len() > 4 {
            return false;
        }
        match parse_unsigned(fraction_string) {
            Some(v) => seconds = v as f64 / (60.0 * pow10(fraction_string.len())),
            None => return false,
        }
        // Original: `if (seconds > 1.0) return false;` - unerreichbar: hoechstens 4 Ziffern, v < 10^len, also seconds < 1/60
    } else if rest1[2] == b':' {
        let seconds_string = &rest1[3..];
        if seconds_string.len() != 2 {
            return false;
        }
        match parse_unsigned(seconds_string) {
            Some(v) if v < 60 => seconds = v as f64 / 3600.,
            _ => return false,
        }
    } else {
        return false;
    }
    let mut value = degrees as f64 + minutes as f64 / 60. + seconds;
    if negative {
        value = -value;
    }
    *dest = Angle::degrees(value);
    true
}

fn parse_runway_direction(src: &[u8], dest: &mut Runway) -> bool {
    let mut src = src;
    let (_, after_space) = split_last(src, b' ');
    if !after_space.is_empty() {
        src = after_space;
    }
    src = split(src, b' ').0;
    if src.len() != 4 {
        return false;
    }
    let a1_ = parse_unsigned(&src[0..2]);
    let a2_ = parse_unsigned(&src[2..4]);
    let (a1_, a2_) = match (a1_, a2_) {
        (Some(a), Some(b)) => (a, b),
        _ => return false,
    };
    let mut a1 = a1_ * 10;
    let mut a2 = a2_ * 10;
    if a1 > 360 || a2 > 360 {
        return false;
    }
    if a1 == 360 {
        a1 = 0;
    }
    if a2 == 360 {
        a2 = 0;
    }
    if a1 != a2 && (a1 + 180) % 360 != a2 {
        return false;
    }
    dest.set_direction_degrees(a1);
    true
}

fn parse_altitude(src: &[u8], dest: &mut f64) -> bool {
    let mut src = src;
    let mut unit = Unit::Meter;
    if src.ends_with(b"f") || src.ends_with(b"F") {
        unit = Unit::Feet;
    } else if !src.ends_with(b"m") && !src.ends_with(b"M") {
        return false;
    }
    src = &src[..src.len() - 1];
    match parse_int(src) {
        None => false,
        Some(v) => {
            *dest = to_sys_unit(v as f64, unit);
            true
        }
    }
}

fn parse_flags(src: &[u8], dest: &mut Waypoint) -> bool {
    for &ch in src {
        match ch {
            b'A' | b'a' => dest.type_ = WaypointType::Airfield,
            b'T' | b't' => dest.flags.turn_point = true,
            b'L' | b'l' => {
                if dest.type_ != WaypointType::Airfield {
                    dest.type_ = WaypointType::Outlanding;
                }
            }
            b'H' | b'h' => dest.flags.home = true,
            b'S' | b's' => dest.flags.start_point = true,
            b'F' | b'f' => dest.flags.finish_point = true,
            _ => {}
        }
    }
    true
}

pub struct WaypointReaderWinPilot<'a> {
    factory: WaypointFactory<'a>,
    string_converter: StringConverter,
    first: bool,
    pub welt2000_format: bool,
}

impl<'a> WaypointReaderWinPilot<'a> {
    pub fn new(factory: WaypointFactory<'a>) -> Self {
        Self { factory, string_converter: StringConverter::default(), first: true, welt2000_format: false }
    }
}

impl WaypointLineParser for WaypointReaderWinPilot<'_> {
    fn parse_line(&mut self, line: &[u8], waypoints: &mut Waypoints) -> Result<bool, ConvertError> {
        if line.is_empty() {
            return Ok(true);
        }
        if line[0] == b'*' {
            if self.first {
                self.first = false;
                self.welt2000_format = find_sub(line, b"WRITTEN BY WELT2000");
            }
            return Ok(true);
        }
        let mut rest = line;
        next_column(&mut rest);
        let mut location = GeoPoint::zero();
        if !parse_angle(next_column(&mut rest), &mut location.latitude, true) {
            return Ok(false);
        }
        if !parse_angle(next_column(&mut rest), &mut location.longitude, false) {
            return Ok(false);
        }
        location.normalize();
        let mut w = self.factory.create(location);
        if parse_altitude(next_column(&mut rest), &mut w.elevation) {
            w.has_elevation = true;
        } else {
            self.factory.fallback_elevation(&mut w);
        }
        parse_flags(next_column(&mut rest), &mut w);
        w.name = self.string_converter.convert(next_column(&mut rest))?;
        if w.name.is_empty() {
            return Ok(false);
        }
        let comment = next_column(&mut rest);
        w.comment = self.string_converter.convert(comment)?;
        parse_runway_direction(comment, &mut w.runway);
        waypoints.append_new(w);
        Ok(true)
    }
}
