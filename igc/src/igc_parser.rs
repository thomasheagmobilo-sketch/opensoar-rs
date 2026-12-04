// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Übersetzung von IGC/IGCParser.hpp / IGC/IGCParser.cpp.
//!
//! Alle Zeilen sind C-Strings (Bytes bis zum ersten NUL). Wo das Original
//! beim Fehlschlag Ausgabeobjekte schon teilweise geändert hat, geschieht
//! das hier in derselben Reihenfolge.

use basis_core::time::{BrokenDate, BrokenTime};
use geo_core::GeoPoint;
use math_core::Angle;

use crate::cscan::{at, cstr, strlen, strtoul10, ScanFail, Scanner};
use crate::igc_declaration::{IgcDeclarationHeader, IgcDeclarationTurnpoint};
use crate::igc_extensions::{IgcExtension, IgcExtensions};
use crate::igc_fix::IgcFix;
use crate::igc_header::IgcHeader;

/// Character table for base-36.
const C36: &[u8; 36] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ";

/// Convert a 5 digit logger serial to a 3 letter logger id.
fn import_deprecated_logger_serial(id: &mut [u8; 4], serial: u32) {
    id[0] = C36[((serial / 36 / 36) % 36) as usize];
    id[1] = C36[((serial / 36) % 36) as usize];
    id[2] = C36[(serial % 36) as usize];
    id[3] = 0;
}

/// `IGCParseHeader`: IGC "A" record.
pub fn igc_parse_header(line: &[u8], header: &mut IgcHeader) -> bool {
    /* sample from CAI302: "ACAM3OV" */
    /* sample from Colibri: "ALXN13103FLIGHT:1" */
    let line = cstr(line);

    if at(line, 0) != b'A' {
        return false;
    }

    let line = &line[1..];
    let length = line.len();
    if length < 6 {
        return false;
    }

    header.manufacturer[..3].copy_from_slice(&line[..3]);
    header.manufacturer[3] = 0;
    let line = &line[3..];

    let (serial, used) = strtoul10(line);
    let line = if used == 5 {
        /* deprecated: numeric serial, 5 digits (e.g. from Colibri) */
        import_deprecated_logger_serial(&mut header.id, serial as u32);
        &line[5..]
    } else {
        header.id[..3].copy_from_slice(&line[..3]);
        header.id[3] = 0;
        &line[3..]
    };

    header.flight = match line.iter().position(|&b| b == b':') {
        Some(p) => strtoul10(&line[p + 1..]).0 as u32,
        None => 0,
    };

    true
}

/// `IGCParseDateRecord`: IGC "HFDTE" record.
pub fn igc_parse_date_record(line: &[u8], date: &mut BrokenDate) -> bool {
    let mut line = cstr(line);
    if !line.starts_with(b"HFDTE") {
        return false;
    }
    line = &line[5..];

    if line.starts_with(b"DATE") {
        line = &line[4..];
    }

    if at(line, 0) == b':' {
        line = &line[1..];
    }

    let (value, used) = strtoul10(line);
    if used != 6 {
        return false;
    }

    date.year = (1990 + (value.wrapping_add(10)) % 100) as u16; /* Y2090 bug! */
    date.month = ((value / 100) % 100) as u8;
    date.day = (value / 10000) as u8;

    date.is_plausible()
}

fn parse_two_digits(p: &[u8]) -> i32 {
    let (a, b) = (at(p, 0), at(p, 1));
    if !a.is_ascii_digit() || !b.is_ascii_digit() {
        return -1;
    }
    (a - b'0') as i32 * 10 + (b - b'0') as i32
}

fn check_three_alpha_numeric(src: &[u8]) -> bool {
    at(src, 0).is_ascii_alphanumeric()
        && at(src, 1).is_ascii_alphanumeric()
        && at(src, 2).is_ascii_alphanumeric()
}

/// `IGCParseExtensions`: IGC "I" record.
pub fn igc_parse_extensions(buffer: &[u8], extensions: &mut IgcExtensions) -> bool {
    let mut buffer = cstr(buffer);

    if at(buffer, 0) != b'I' {
        return false;
    }
    buffer = &buffer[1..];

    let mut count = parse_two_digits(buffer);
    if count < 0 {
        return false;
    }

    buffer = &buffer[2..];

    extensions.clear();

    while count > 0 {
        count -= 1;

        let start = parse_two_digits(buffer);
        if start < 8 {
            return false;
        }

        buffer = &buffer[2..];

        let finish = parse_two_digits(buffer);
        if finish < start {
            return false;
        }

        buffer = &buffer[2..];

        if !check_three_alpha_numeric(buffer) {
            return false;
        }

        if extensions.full() {
            return false;
        }

        let mut x = IgcExtension { start: start as u16, finish: finish as u16, code: [0; 4] };
        x.code[..3].copy_from_slice(&buffer[..3]);
        extensions.append(x);

        buffer = &buffer[3..];
    }

    true
}

/// `ParseUnsigned`: Wert oder -1 bei Fehler (Zeichen hinter dem Zeilenende = NUL).
fn parse_unsigned(s: &[u8], p: usize, end: usize) -> i32 {
    let mut value: u32 = 0;
    for i in p..end {
        let c = at(s, i);
        if !c.is_ascii_digit() {
            return -1;
        }
        value = value.wrapping_mul(10).wrapping_add((c - b'0') as u32);
    }
    value as i32
}

fn parse_extension_value(s: &[u8], p: usize, end: usize, value_r: &mut i16) {
    let value = parse_unsigned(s, p, end);
    if value >= 0 {
        *value_r = value as i16;
    }
}

/// `ParseExtensionValueN`. Im Original ist `p - end` (size_t) bei `p <= end` entweder 0
/// oder riesig; der Aufrufer erzwingt `start - 1 < finish` (assert finish >= start), also ist
/// `p - end` immer riesig und die Prüfung "string is too short" unerreichbar (Beweis Rest).
fn parse_extension_value_n(s: &[u8], p: usize, end: usize, n: usize, value_r: &mut i16) {
    let diff = (p as isize).wrapping_sub(end as isize) as usize;
    if n > diff {
        /* string is too short */
        return;
    }
    let value = parse_unsigned(s, p, p + n);
    if value >= 0 {
        *value_r = value as i16;
    }
}

/// `IGCParseFix`: IGC "B" record.
pub fn igc_parse_fix(buffer: &[u8], extensions: &IgcExtensions, fix: &mut IgcFix) -> bool {
    let buffer = cstr(buffer);

    if at(buffer, 0) != b'B' {
        return false;
    }

    let mut time = BrokenTime::new(0, 0, 0);
    if !igc_parse_time(&buffer[1..], &mut time) {
        return false;
    }

    let rest = if buffer.len() > 24 { &buffer[24..] } else { &buffer[buffer.len()..] };
    let mut sc = Scanner::new(rest);
    let valid_char = match sc.read_char() {
        Ok(c) => c,
        Err(_) => return false,
    };
    let pressure_altitude = match sc.read_i32(5) {
        Ok(v) => v,
        Err(_) => return false,
    };
    let gps_altitude = match sc.read_i32(5) {
        Ok(v) => v,
        Err(_) => return false,
    };

    if valid_char == b'A' {
        fix.gps_valid = true;
    } else if valid_char == b'V' {
        fix.gps_valid = false;
    } else {
        return false;
    }

    fix.gps_altitude = gps_altitude;
    fix.pressure_altitude = pressure_altitude;

    /* der `%c` oben hat ein Zeichen ab Stelle 24 gelesen: buffer.len() > 24 */
    let loc_src = &buffer[7..];
    if !igc_parse_location(loc_src, &mut fix.location) {
        return false;
    }

    fix.time = time;

    fix.clear_extensions();

    let line_length = strlen(buffer);
    for extension in extensions.iter() {
        assert!(extension.start > 0);
        assert!(extension.finish >= extension.start);

        if extension.finish as usize > line_length {
            /* exceeds the input line length */
            continue;
        }

        let start = extension.start as usize - 1;
        let finish = extension.finish as usize;
        let code = &extension.code[..3];

        if code == b"ENL" {
            parse_extension_value(buffer, start, finish, &mut fix.enl);
        } else if code == b"RPM" {
            parse_extension_value(buffer, start, finish, &mut fix.rpm);
        } else if code == b"HDM" {
            parse_extension_value(buffer, start, finish, &mut fix.hdm);
        } else if code == b"HDT" {
            parse_extension_value(buffer, start, finish, &mut fix.hdt);
        } else if code == b"TRM" {
            parse_extension_value(buffer, start, finish, &mut fix.trm);
        } else if code == b"TRT" {
            parse_extension_value(buffer, start, finish, &mut fix.trt);
        } else if code == b"GSP" {
            parse_extension_value_n(buffer, start, finish, 3, &mut fix.gsp);
        } else if code == b"IAS" {
            parse_extension_value_n(buffer, start, finish, 3, &mut fix.ias);
        } else if code == b"TAS" {
            parse_extension_value_n(buffer, start, finish, 3, &mut fix.tas);
        } else if code == b"SIU" {
            parse_extension_value(buffer, start, finish, &mut fix.siu);
        }
    }

    true
}

/// `IGCParseLocation`: DDMMmmm[N/S]DDDMMmmm[E/W]
pub fn igc_parse_location(buffer: &[u8], location: &mut GeoPoint) -> bool {
    let mut sc = Scanner::new(buffer);

    macro_rules! tryf {
        ($e:expr) => {
            match $e {
                Ok(v) => v,
                Err(_) => return false,
            }
        };
    }

    let lat_degrees = tryf!(sc.read_u32(2));
    let lat_minutes = tryf!(sc.read_u32(5));
    let lat_char = tryf!(sc.read_char());
    let lon_degrees = tryf!(sc.read_u32(3));
    let lon_minutes = tryf!(sc.read_u32(5));
    let lon_char = tryf!(sc.read_char());

    if lat_degrees >= 90 || lat_minutes >= 60000 || (lat_char != b'N' && lat_char != b'S') {
        return false;
    }

    if lon_degrees >= 180 || lon_minutes >= 60000 || (lon_char != b'E' && lon_char != b'W') {
        return false;
    }

    location.latitude = Angle::degrees(lat_degrees as f64 + lat_minutes as f64 / 60000.);
    if lat_char == b'S' {
        location.latitude.flip();
    }

    location.longitude = Angle::degrees(lon_degrees as f64 + lon_minutes as f64 / 60000.);
    if lon_char == b'W' {
        location.longitude.flip();
    }

    true
}

/// `IGCParseTime`: HHMMSS. `time` wird auch bei unplausibler Zeit gesetzt.
pub fn igc_parse_time(buffer: &[u8], time: &mut BrokenTime) -> bool {
    let mut sc = Scanner::new(buffer);
    let hour = match sc.read_u32(2) {
        Ok(v) => v,
        Err(_) => return false,
    };
    let minute = match sc.read_u32(2) {
        Ok(v) => v,
        Err(_) => return false,
    };
    let second = match sc.read_u32(2) {
        Ok(v) => v,
        Err(_) => return false,
    };

    *time = BrokenTime::new(hour, minute, second);
    time.is_plausible()
}

fn igc_parse_date(buffer: &[u8], date: &mut BrokenDate) -> bool {
    let mut sc = Scanner::new(buffer);
    let day = match sc.read_u32(2) {
        Ok(v) => v,
        Err(_) => return false,
    };
    let month = match sc.read_u32(2) {
        Ok(v) => v,
        Err(_) => return false,
    };
    let year = match sc.read_u32(2) {
        Ok(v) => v,
        Err(_) => return false,
    };

    *date = BrokenDate::new(year.wrapping_add(2000), month, day);
    date.is_plausible()
}

fn tail(line: &[u8], off: usize) -> &[u8] {
    if line.len() > off { &line[off..] } else { &line[line.len()..] }
}

/// `IGCParseDeclarationHeader`: IGC "C" header record.
pub fn igc_parse_declaration_header(line: &[u8], header: &mut IgcDeclarationHeader) -> bool {
    let line = cstr(line);
    if at(line, 0) != b'C' || strlen(line) < 25 {
        return false;
    }

    if !igc_parse_date(tail(line, 1), &mut header.datetime.date) {
        return false;
    }

    if !igc_parse_time(tail(line, 7), &mut header.datetime.time) {
        return false;
    }

    if !igc_parse_date(tail(line, 13), &mut header.flight_date) {
        header.flight_date.clear();
    }

    /* `!sscanf(...)`: EOF (-1) ist "wahr", nur 0 (Zeichen passt nicht) bricht ab */
    let mut sc = Scanner::new(tail(line, 23));
    match sc.read_u32(2) {
        Ok(v) => header.num_turnpoints = v,
        Err(ScanFail::Match) => return false,
        Err(ScanFail::Eof) => {}
    }
    if header.num_turnpoints > 99 {
        return false;
    }

    header.task_id.copy_from_slice(&line[19..23]);

    header.task_name.assign(tail(line, 25));
    true
}

/// `IGCParseDeclarationTurnpoint`: IGC "C" turnpoint record.
pub fn igc_parse_declaration_turnpoint(line: &[u8], tp: &mut IgcDeclarationTurnpoint) -> bool {
    let line = cstr(line);
    if at(line, 0) != b'C' || strlen(line) < 18 {
        return false;
    }

    if !igc_parse_location(tail(line, 1), &mut tp.location) {
        return false;
    }

    tp.name.assign(tail(line, 18));
    true
}
