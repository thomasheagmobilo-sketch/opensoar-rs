// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Waypoint/WaypointReaderFS.cpp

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

fn parse_angle(src: &[u8], angle: &mut Angle) -> bool {
    let is_positive;
    let c = at(src, 0);
    if c == b'N' || c == b'n' || c == b'E' || c == b'e' {
        is_positive = true;
    } else if c == b'S' || c == b's' || c == b'W' || c == b'w' {
        is_positive = false;
    } else {
        return false;
    }
    let mut p = 1usize;
    let (deg, end) = strtol(src, p, 10);
    if end == p || at(src, end) != b' ' {
        return false;
    }
    p = end;
    let (min, end) = strtol(src, p, 10);
    if end == p || at(src, end) != b' ' {
        return false;
    }
    p = end;
    let (sec, end) = strtod(src, p);
    if end == p || at(src, end) != b' ' {
        return false;
    }
    let mut value = deg as f64 + min as f64 / 60. + sec / 3600.;
    if !is_positive {
        value = -value;
    }
    *angle = Angle::degrees(value);
    true
}

fn parse_location(src: &[u8], p: &mut GeoPoint) -> bool {
    let mut lon = Angle::zero();
    let mut lat = Angle::zero();
    if !parse_angle(src, &mut lat) {
        return false;
    }
    // Original: `ParseAngle(src + 17, lon)` - parse_line verlangt mindestens 47 Zeichen, src (ab Spalte 10) hat also mindestens 37
    let rest = &src[17..];
    if !parse_angle(rest, &mut lon) {
        return false;
    }
    p.longitude = lon;
    p.latitude = lat;
    p.normalize();
    true
}

fn parse_location_utm(src: &[u8], p: &mut GeoPoint) -> bool {
    let (zone_number, end) = strtol(src, 0, 10);
    if end == 0 {
        return false;
    }
    let zone_letter = at(src, end);
    let start = end + 1;
    let (easting, end) = strtol(src, start, 10);
    if end == start || at(src, end) != b' ' {
        return false;
    }
    let start = end;
    let (northing, end) = strtol(src, start, 10);
    if end == start || at(src, end) != b' ' {
        return false;
    }
    let u = UTM::new(zone_number as u8, zone_letter as char, easting as f64, northing as f64);
    *p = u.to_geo_point();
    p.normalize();
    true
}

fn parse_altitude(src: &[u8], dest: &mut f64) -> bool {
    let (alt, end) = strtol(src, 0, 10);
    if end == 0 {
        return false;
    }
    *dest = alt as f64;
    true
}

pub struct WaypointReaderFS<'a> {
    factory: WaypointFactory<'a>,
    string_converter: StringConverter,
    is_utm: bool,
}

impl<'a> WaypointReaderFS<'a> {
    pub fn new(factory: WaypointFactory<'a>) -> Self {
        Self { factory, string_converter: StringConverter::default(), is_utm: false }
    }

    pub fn verify_format(contents: &[u8]) -> bool {
        contents.starts_with(b"$FormatUTM") || contents.starts_with(b"$FormatGEO")
    }
}

impl WaypointLineParser for WaypointReaderFS<'_> {
    fn parse_line(&mut self, line: &[u8], waypoints: &mut Waypoints) -> Result<bool, ConvertError> {
        if line.is_empty() {
            return Ok(true);
        }
        if line[0] == b'$' {
            if line.starts_with(b"$FormatUTM") {
                self.is_utm = true;
            }
            return Ok(true);
        }
        let len = line.len();
        let utm = self.is_utm;
        if len < if utm { 39 } else { 47 } {
            return Ok(false);
        }
        let mut location = GeoPoint::zero();
        let ok = if utm {
            parse_location_utm(&line[9..], &mut location)
        } else {
            parse_location(&line[10..], &mut location)
        };
        if !ok {
            return Ok(false);
        }
        let mut w = self.factory.create(location);
        w.name = self.string_converter.convert(&line[..8])?;
        if parse_altitude(&line[if utm { 32 } else { 41 }..], &mut w.elevation) {
            w.has_elevation = true;
        } else {
            self.factory.fallback_elevation(&mut w);
        }
        if len > if utm { 38 } else { 47 } {
            w.comment = self.string_converter.convert(&line[if utm { 38 } else { 47 }..])?;
        }
        waypoints.append_new(w);
        Ok(true)
    }
}
