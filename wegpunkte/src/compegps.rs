// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Waypoint/WaypointReaderCompeGPS.cpp

use crate::bytes::*;
use crate::factory::WaypointFactory;
use crate::reader_base::WaypointLineParser;
use crate::string_converter::{ConvertError, StringConverter};
use engine_trace_wp::waypoint::Waypoints;
use geo_core::GeoPoint;
use geo_core::utm::UTM;
use math_core::Angle;
use profile_core::number_parser::{strtod, strtol};

/// Zeichen an Stelle i der C-Zeichenkette (0 hinter dem Ende)
fn at(s: &[u8], i: usize) -> u8 {
    s.get(i).copied().unwrap_or(0)
}

/// `src` ist der Zeiger als Index in die Zeile
fn parse_angle(line: &[u8], src: &mut usize, angle: &mut Angle) -> bool {
    let (value, end) = strtod(line, *src);
    if end == *src {
        return false;
    }
    *src = end;
    *angle = Angle::degrees(value);
    let mut found = false;
    while at(line, *src) != b' ' && at(line, *src) != 0 {
        if !found {
            let c = at(line, *src);
            if c == b'N' || c == b'n' || c == b'E' || c == b'e' {
                found = true;
            } else if c == b'S' || c == b's' || c == b'W' || c == b'w' {
                found = true;
                angle.flip();
            }
        }
        *src += 1;
    }
    found
}

fn parse_location(line: &[u8], src: &mut usize, p: &mut GeoPoint) -> bool {
    if at(line, *src) != b'A' {
        return false;
    }
    *src += 1;
    while at(line, *src) == b' ' {
        *src += 1;
    }
    let mut lat = Angle::zero();
    let mut lon = Angle::zero();
    if !parse_angle(line, src, &mut lat) || !parse_angle(line, src, &mut lon) {
        return false;
    }
    p.longitude = lon;
    p.latitude = lat;
    p.normalize();
    true
}

fn parse_location_utm(line: &[u8], src: &mut usize, p: &mut GeoPoint) -> bool {
    let (zone_number, end) = strtol(line, *src, 10);
    if end == *src {
        return false;
    }
    *src = end;
    let zone_letter = at(line, *src);
    *src += 1;
    let (easting, end) = strtol(line, *src, 10);
    if end == *src || at(line, end) != b' ' {
        return false;
    }
    *src = end;
    let (northing, end) = strtol(line, *src, 10);
    if end == *src || at(line, end) != b' ' {
        return false;
    }
    let u = UTM::new(zone_number as u8, zone_letter as char, easting as f64, northing as f64);
    *p = u.to_geo_point();
    p.normalize();
    *src = end;
    true
}

fn parse_altitude(line: &[u8], src: &mut usize, dest: &mut f64) -> bool {
    let (value, end) = strtod(line, *src);
    if end == *src {
        return false;
    }
    *dest = value;
    *src = end;
    true
}

/// strstr(line + from, " ") als Index, None wenn nicht gefunden
fn find_space(line: &[u8], from: usize) -> Option<usize> {
    if from >= line.len() {
        return None;
    }
    line[from..].iter().position(|&c| c == b' ').map(|i| from + i)
}

pub struct WaypointReaderCompeGPS<'a> {
    factory: WaypointFactory<'a>,
    string_converter: StringConverter,
    is_utm: bool,
}

impl<'a> WaypointReaderCompeGPS<'a> {
    pub fn new(factory: WaypointFactory<'a>) -> Self {
        Self { factory, string_converter: StringConverter::default(), is_utm: false }
    }

    pub fn verify_format(contents: &[u8]) -> bool {
        let mut contents = contents;
        if contents.starts_with(b"B ") {
            contents = split(contents, b'\n').1;
        }
        contents.starts_with(b"G  WGS 84")
    }
}

impl WaypointLineParser for WaypointReaderCompeGPS<'_> {
    fn parse_line(&mut self, line: &[u8], waypoints: &mut Waypoints) -> Result<bool, ConvertError> {
        let c0 = at(line, 0);
        if c0 == b'G' || c0 == b'B' {
            return Ok(true);
        }
        if line.starts_with(b"U  0") {
            self.is_utm = true;
            return Ok(true);
        }
        if c0 != b'W' {
            return Ok(true);
        }
        let mut pos = 1usize;
        while at(line, pos) == b' ' {
            pos += 1;
        }
        let name = pos;
        let space = match find_space(line, pos) {
            Some(i) => i,
            None => return Ok(false),
        };
        // Original: `if (name_length == 0) return false;` - unerreichbar: hinter den Leerzeichen steht kein ' ' mehr, space > name
        let name_length = space - name;
        pos = space;
        while at(line, pos) == b' ' {
            pos += 1;
        }
        let mut location = GeoPoint::zero();
        let ok = if self.is_utm {
            parse_location_utm(line, &mut pos, &mut location)
        } else {
            parse_location(line, &mut pos, &mut location)
        };
        if !ok {
            return Ok(false);
        }
        while at(line, pos) == b' ' {
            pos += 1;
        }
        pos = match find_space(line, pos) {
            Some(i) => i + 1,
            None => return Ok(false),
        };
        pos = match find_space(line, pos) {
            Some(i) => i + 1,
            None => return Ok(false),
        };
        let mut w = self.factory.create(location);
        w.name = self.string_converter.convert(&line[name..name + name_length])?;
        if parse_altitude(line, &mut pos, &mut w.elevation) {
            w.has_elevation = true;
        } else {
            self.factory.fallback_elevation(&mut w);
        }
        while at(line, pos) == b' ' {
            pos += 1;
        }
        let rest = if pos < line.len() { &line[pos..] } else { &line[line.len()..] };
        w.comment = self.string_converter.convert(rest)?;
        waypoints.append_new(w);
        Ok(true)
    }
}
