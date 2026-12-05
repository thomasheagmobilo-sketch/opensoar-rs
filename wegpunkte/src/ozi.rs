// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Waypoint/WaypointReaderOzi.cpp

use crate::bytes::*;
use crate::factory::WaypointFactory;
use crate::reader_base::WaypointLineParser;
use crate::string_converter::{ConvertError, StringConverter};
use basis_core::units::{Unit, to_sys_unit};
use engine_trace_wp::waypoint::Waypoints;
use geo_core::GeoPoint;
use math_core::Angle;
use profile_core::number_parser::strtod;

fn parse_angle(src: &[u8], angle: &mut Angle) -> bool {
    let (deg, end) = strtod(src, 0);
    if end == 0 {
        return false;
    }
    *angle = Angle::degrees(deg);
    true
}

fn next_column<'a>(line: &mut &'a [u8]) -> &'a [u8] {
    let (value, rest) = split(line, b',');
    *line = rest;
    strip(value)
}

/// StaticString<40>(string_view): auf 39 Bytes gekürzt
fn static_string_40(s: &[u8]) -> &[u8] {
    if s.len() >= 40 { &s[..39] } else { s }
}

pub struct WaypointReaderOzi<'a> {
    factory: WaypointFactory<'a>,
    string_converter: StringConverter,
    ignore_lines: u32,
}

impl<'a> WaypointReaderOzi<'a> {
    pub fn new(factory: WaypointFactory<'a>) -> Self {
        Self { factory, string_converter: StringConverter::default(), ignore_lines: 4 }
    }

    pub fn verify_format(contents: &[u8]) -> bool {
        contents.starts_with(b"OziExplorer Waypoint File")
    }
}

impl WaypointLineParser for WaypointReaderOzi<'_> {
    fn parse_line(&mut self, line: &[u8], waypoints: &mut Waypoints) -> Result<bool, ConvertError> {
        if line.is_empty() {
            return Ok(true);
        }
        if self.ignore_lines > 0 {
            self.ignore_lines -= 1;
            return Ok(true);
        }
        let mut rest = line;
        let mut number = 0u32;
        parse_unsigned_to_prefix(next_column(&mut rest), &mut number);
        let name = to_string(&self.string_converter.convert(next_column(&mut rest))?);
        let mut location = GeoPoint::zero();
        if !parse_angle(static_string_40(next_column(&mut rest)), &mut location.latitude) {
            return Ok(false);
        }
        if !parse_angle(static_string_40(next_column(&mut rest)), &mut location.longitude) {
            return Ok(false);
        }
        location.normalize();
        for _ in 0..6 {
            next_column(&mut rest); // Datum, Symbol, Status, Anzeige, Vorder-, Hintergrundfarbe
        }
        let comment = to_string(&self.string_converter.convert(next_column(&mut rest))?);
        for _ in 0..3 {
            next_column(&mut rest); // Pfeilrichtung, Garmin-Format, Nähe
        }
        let mut elevation_feet = parse_int(next_column(&mut rest));
        if elevation_feet == Some(-777) {
            elevation_feet = None;
        }
        let mut w = self.factory.create(location);
        w.original_id = number;
        w.name = name;
        w.comment = comment;
        if let Some(ft) = elevation_feet {
            w.elevation = to_sys_unit(ft as f64, Unit::Feet);
            w.has_elevation = true;
        } else {
            self.factory.fallback_elevation(&mut w);
        }
        waypoints.append_new(w);
        Ok(true)
    }
}
