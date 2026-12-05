// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Waypoint/WaypointReaderSeeYou.cpp (`ParseSeeYou`)

use crate::buffered_reader::BufferedReader;
use crate::bytes::*;
use crate::csv::{CsvError, read_csv_record};
use crate::factory::WaypointFactory;
use crate::string_converter::{ConvertError, StringConverter};
use basis_core::units::{Unit, to_sys_unit};
use engine_trace_wp::waypoint::{RadioFrequency, WaypointType, Waypoints};
use geo_core::GeoPoint;
use math_core::{Angle, uround};

#[derive(Debug, PartialEq, Eq)]
pub enum ParseError {
    Csv(CsvError),
    Convert(ConvertError),
}

impl From<CsvError> for ParseError {
    fn from(e: CsvError) -> Self {
        ParseError::Csv(e)
    }
}

impl From<ConvertError> for ParseError {
    fn from(e: ConvertError) -> Self {
        ParseError::Convert(e)
    }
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
    let (degrees_minutes_string, fraction_string) = split(src, b'.');
    if fraction_string.len() != 3 {
        return false;
    }
    let degrees_minutes = match parse_unsigned(degrees_minutes_string) {
        Some(v) => v,
        None => return false,
    };
    let degrees = (degrees_minutes / 100).min(if lat { 90 } else { 180 });
    let minutes = degrees_minutes % 100;
    let fraction = match parse_unsigned(fraction_string) {
        Some(v) => v,
        None => return false,
    };
    let mut value = (degrees as f64 + minutes as f64 / 60.) + fraction as f64 / 60000.;
    if negative {
        value = -value;
    }
    *dest = Angle::degrees(value);
    true
}

fn parse_altitude(src: &[u8], dest: &mut f64) -> bool {
    let mut src = src;
    let mut unit = Unit::Meter;
    if remove_suffix(&mut src, b"ft") || remove_suffix(&mut src, b"FT") {
        unit = Unit::Feet;
    } else if !remove_suffix(&mut src, b"m") && !remove_suffix(&mut src, b"M") {
        return false;
    }
    match parse_decimal(src) {
        None => false,
        Some(v) => {
            *dest = to_sys_unit(v, unit);
            true
        }
    }
}

fn parse_distance(src: &[u8], dest: &mut f64) -> bool {
    let mut src = src;
    let mut unit = Unit::Meter;
    if remove_suffix(&mut src, b"ml") || remove_suffix(&mut src, b"ML") {
        unit = Unit::StatuteMiles;
    } else if remove_suffix(&mut src, b"nm") || remove_suffix(&mut src, b"NM") {
        unit = Unit::NauticalMiles;
    } else if remove_suffix(&mut src, b"ft") || remove_suffix(&mut src, b"FT") {
        unit = Unit::Feet;
    } else if !remove_suffix(&mut src, b"m") && !remove_suffix(&mut src, b"M") {
        return false;
    }
    match parse_decimal(src) {
        None => false,
        Some(v) => {
            *dest = to_sys_unit(v, unit);
            true
        }
    }
}

fn parse_style(src: &[u8], type_: &mut WaypointType) -> bool {
    let style = match parse_unsigned(src) {
        Some(v) => v,
        None => return false,
    };
    use WaypointType::*;
    match style {
        3 => *type_ = Outlanding,
        2 | 4 | 5 => *type_ = Airfield,
        6 => *type_ = MountainPass,
        7 => *type_ = MountainTop,
        8 => *type_ = Obstacle,
        9 => *type_ = Vor,
        10 => *type_ = Ndb,
        11 => *type_ = Tower,
        12 => *type_ = Dam,
        13 => *type_ = Tunnel,
        14 => *type_ = Bridge,
        15 => *type_ = Powerplant,
        16 => *type_ = Castle,
        17 => *type_ = Intersection,
        18 => *type_ = Marker,
        19 => *type_ = ReportingPoint,
        20 => *type_ = PgTakeoff,
        21 => *type_ = PgLanding,
        _ => {}
    }
    true
}

/// `ParseSeeYou(factory, waypoints, reader)`: Rückgabe = „Aufgabenabschnitt gefunden“
pub fn parse_see_you(
    factory: &WaypointFactory,
    waypoints: &mut Waypoints,
    reader: &mut BufferedReader,
) -> Result<bool, ParseError> {
    let mut string_converter = StringConverter::default();

    const I_NAME: usize = 0;
    const I_SHORTNAME: usize = 1;
    const I_LATITUDE: usize = 3;
    const I_LONGITUDE: usize = 4;
    const I_ELEVATION: usize = 5;
    const I_STYLE: usize = 6;
    const I_RWDIR: usize = 7;
    const I_RWLEN: usize = 8;
    const I_RWWIDTH: usize = 9;
    const I_USERDATA: usize = 12;
    const I_PICS: usize = 13;

    let mut i_frequency = 9usize;
    let mut i_description = 10usize;
    let mut tasks;
    let mut first_line = true;

    loop {
        let (params_num, params) = read_csv_record(reader, 14)?;

        if first_line {
            first_line = false;
            if params_num == 0 {
                return Ok(false);
            }
            if eq_ignore_case(&params[I_LATITUDE], b"lat") {
                if params_num > I_RWWIDTH && params[I_RWWIDTH] == b"rwwidth" {
                    i_frequency = 10;
                    i_description = 11;
                }
                continue;
            }
        }

        tasks = params_num == 1 && eq_ignore_case(&params[0], b"-----Related Tasks-----");
        if params_num == 0 || tasks {
            break;
        }

        if (params_num == 1 && params[0].is_empty()) || params[0].starts_with(b"*") {
            continue;
        }

        let mut location = GeoPoint::zero();
        if params_num <= I_LATITUDE || !parse_angle(&params[I_LATITUDE], &mut location.latitude, true) {
            continue;
        }
        if params_num <= I_LONGITUDE || !parse_angle(&params[I_LONGITUDE], &mut location.longitude, false) {
            continue;
        }
        location.normalize();

        let mut w = factory.create(location);

        if params_num == 0 || params[I_NAME].is_empty() {
            continue;
        }
        w.name = to_string(&string_converter.convert(&params[I_NAME])?);

        if params_num > I_ELEVATION
            && !params[I_ELEVATION].is_empty()
            && parse_altitude(&params[I_ELEVATION], &mut w.elevation)
        {
            w.has_elevation = true;
        } else {
            factory.fallback_elevation(&mut w);
        }

        if params_num > I_STYLE && !params[I_STYLE].is_empty() {
            parse_style(&params[I_STYLE], &mut w.type_);
        }

        w.flags.turn_point = true;

        if params_num <= I_SHORTNAME {
            continue;
        }
        w.shortname = to_string(&string_converter.convert(&params[I_SHORTNAME])?);

        if w.is_landable() {
            if params_num > i_frequency && !params[i_frequency].is_empty() {
                w.radio_frequency = RadioFrequency::parse(&to_string(&params[i_frequency]));
            }

            let mut rwlen = -1.0f64;
            if params_num > I_RWLEN
                && !params[I_RWLEN].is_empty()
                && parse_distance(&params[I_RWLEN], &mut rwlen)
                && rwlen > 0.0
                && rwlen <= 30000.0
            {
                w.runway.set_length(uround(rwlen));
            }

            if params_num > I_RWDIR
                && !params[I_RWDIR].is_empty()
                && let Some(mut direction) = parse_unsigned(&params[I_RWDIR])
                && direction <= 360
            {
                if direction == 360 {
                    direction = 0;
                }
                w.runway.set_direction_degrees(direction);
            }
        }

        if params_num > i_description && params[i_description].starts_with(b"Hotspot") {
            w.type_ = WaypointType::ThermalHotspot;
        }

        if params_num > i_description {
            w.comment = to_string(&string_converter.convert(&params[i_description])?);
        }

        if params_num > I_USERDATA {
            w.details = to_string(&string_converter.convert(&params[I_USERDATA])?);
        }

        if params_num > I_PICS && !params[I_PICS].is_empty() {
            for piece in split_all(&params[I_PICS], b';') {
                let s = to_string(&string_converter.convert(piece)?);
                w.files_embed.insert(0, s);
            }
        }

        waypoints.append_new(w);
    }

    Ok(tasks)
}
