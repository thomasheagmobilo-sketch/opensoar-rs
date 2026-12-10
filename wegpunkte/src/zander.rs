// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Waypoint/WaypointReaderZander.cpp

use crate::bytes::*;
use crate::factory::WaypointFactory;
use crate::reader_base::WaypointLineParser;
use crate::string_converter::{ConvertError, StringConverter};
use engine_trace_wp::waypoint::{Waypoint, WaypointType, Waypoints};
use geo_core::GeoPoint;
use math_core::Angle;
use profile_core::number_parser::{strtod, strtol};

/// Zeichen an Stelle i der C-Zeichenkette (0 hinter dem Ende)
fn at(s: &[u8], i: usize) -> u8 {
    s.get(i).copied().unwrap_or(0)
}

fn parse_string(
    conv: &mut StringConverter,
    src: &[u8],
    dest: &mut Vec<u8>,
    len: usize,
) -> Result<(), ConvertError> {
    // Original: `if (src.empty()) return false;` - beide Aufrufer reichen nur nichtleere Zeilen (len >= 34, len > 35) durch
    let mut src = strip(src);
    if src.len() > len {
        src = &src[..len];
    }
    // find_first_of("\t\0") sieht als C-Zeichenkette nur den Tabulator
    if let Some(i) = src.iter().position(|&c| c == b'\t') {
        src = &src[..i];
    }
    // Abweichung vom Original (w31): dort ist ParseString noexcept, ein Fehler von Convert (Feld nur aus Hochbytes)
    // endet in std::terminate. Hier bricht stattdessen das Lesen der Datei ab, wie bei den anderen Formaten.
    *dest = conv.convert(src)?;
    Ok(())
}

fn parse_angle(src: &[u8], dest: &mut Angle, lat: bool) -> bool {
    let (mut deg, end) = strtol(src, 0, 10);
    if end == 0 || deg < 0 {
        return false;
    }
    let sec = deg % 100;
    if sec >= 60 {
        return false;
    }
    let min = ((deg - sec) % 10000) / 100;
    if min >= 60 {
        return false;
    }
    deg = (deg - min - sec) / 10000;
    deg = deg.min(if lat { 90 } else { 180 });
    let mut value = deg as f64 + min as f64 / 60. + sec as f64 / 3600.;
    let sign = at(src, end);
    if sign == b'W' || sign == b'w' || sign == b'S' || sign == b's' {
        value = -value;
    }
    *dest = Angle::degrees(value);
    true
}

fn parse_altitude(src: &[u8], dest: &mut f64) -> bool {
    let (val, end) = strtod(src, 0);
    if end == 0 {
        return false;
    }
    *dest = val;
    true
}

fn is(src: &[u8], a: u8, b: u8) -> bool {
    let c0 = at(src, 0);
    let c1 = at(src, 1);
    (c0 == a || c0 == a + 32) && (c1 == b || c1 == b + 32)
}

fn parse_flags(src: &[u8], dest: &mut Waypoint) -> bool {
    dest.flags.turn_point = false;
    if is(src, b'W', b'P') {
        dest.flags.turn_point = true;
    } else if is(src, b'H', b'A') {
        dest.type_ = WaypointType::Airfield;
        dest.flags.turn_point = true;
        dest.flags.home = true;
    } else if is(src, b'W', b'A') {
        dest.type_ = WaypointType::Airfield;
        dest.flags.turn_point = true;
    } else if is(src, b'L', b'F') {
        dest.type_ = WaypointType::Outlanding;
    } else if is(src, b'W', b'L') {
        dest.type_ = WaypointType::Outlanding;
        dest.flags.turn_point = true;
    } else {
        return false;
    }
    true
}

fn parse_flags_from_description(src: &[u8], dest: &mut Waypoint) -> bool {
    if at(src, 0) == b'1' {
        dest.type_ = WaypointType::Airfield;
        dest.flags.turn_point = true;
        return true;
    }
    false
}

pub struct WaypointReaderZander<'a> {
    factory: WaypointFactory<'a>,
    string_converter: StringConverter,
}

impl<'a> WaypointReaderZander<'a> {
    pub fn new(factory: WaypointFactory<'a>) -> Self {
        Self { factory, string_converter: StringConverter::default() }
    }
}

impl WaypointLineParser for WaypointReaderZander<'_> {
    fn parse_line(&mut self, line: &[u8], waypoints: &mut Waypoints) -> Result<bool, ConvertError> {
        if line.is_empty() || line[0] == b'*' {
            return Ok(true);
        }
        let len = line.len();
        if len < 34 {
            return Ok(false);
        }
        let mut location = GeoPoint::zero();
        if !parse_angle(&line[13..], &mut location.latitude, true) {
            return Ok(false);
        }
        if !parse_angle(&line[21..], &mut location.longitude, false) {
            return Ok(false);
        }
        location.normalize();
        let mut w = self.factory.create(location);
        parse_string(&mut self.string_converter, line, &mut w.name, 12)?;
        if parse_altitude(&line[30..], &mut w.elevation) {
            w.has_elevation = true;
        } else {
            self.factory.fallback_elevation(&mut w);
        }
        if len > 35 {
            parse_string(&mut self.string_converter, &line[35..], &mut w.comment, 9)?;
        }
        if (len < 46 || !parse_flags(&line[45..], &mut w))
            && (len < 36 || !parse_flags_from_description(&line[35..], &mut w))
        {
            w.flags.turn_point = true;
        }
        waypoints.append_new(w);
        Ok(true)
    }
}
