// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Weather/METARParser.cpp/.hpp

use crate::metar::{Metar, ParsedMetar};
use basis_core::atmosphere::celsius_to_kelvin;
use basis_core::units::system::to_sys_unit;
use basis_core::{AtmosphericPressure, Unit};
use geo_core::GeoPoint;
use math_core::Angle;
use profile_core::cstr::{at, c_str, string_is_equal_ignore_case, string_is_equal_ignore_case_n};
use profile_core::number_parser::{parse_unsigned, strtod, strtol};

/// class METARLine: zerlegt eine Zeile an Leerzeichen. Das Original dupliziert die Eingabe und setzt NULs;
/// hier bleibt die Zeile unverändert und `next` liefert die Teilstücke (`end` = Ende ohne ein '=' am Schluss).
struct MetarLine {
    line: Vec<u8>,
    data: usize,
    end: usize,
}

impl MetarLine {
    /// Konstruktor: Kopie des C-Strings; ein '=' am Ende (End-of-METAR) wird abgeschnitten
    fn new(content: &[u8]) -> Self {
        let line = content.to_vec();
        let mut end = line.len();
        if end != 0 && line[end - 1] == b'=' {
            end -= 1;
        }
        Self { line, data: 0, end }
    }

    /// Next(): nächstes Teilstück oder None (Trenner ist ' ')
    fn next(&mut self) -> Option<&[u8]> {
        if self.data >= self.end {
            return None;
        }

        let start = self.data;

        // StringFind(data, ' ') sucht im NUL-terminierten Original; hinter `end` steht dort das NUL
        let sep = self.line[start..self.end].iter().position(|&b| b == b' ').map(|i| start + i);
        match sep {
            Some(p) => {
                self.data = p + 1;
                Some(&self.line[start..p])
            }
            None => {
                self.data = self.end;
                Some(&self.line[start..self.end])
            }
        }
    }
}

fn is_digit_ascii(c: u8) -> bool {
    c.is_ascii_digit()
}

/// Detects a token with exactly 4 letters
fn detect_icao_code_token(token: &[u8]) -> bool {
    if token.len() != 4 {
        return false;
    }

    for &c in token {
        if c.is_ascii_uppercase() || c.is_ascii_lowercase() {
            // okay
        } else {
            return false;
        }
    }

    true
}

/// Detects a token with exactly 6 digits and a Z (Zulu = UTC) at the end
fn detect_time_code_token(token: &[u8]) -> bool {
    if token.len() != 7 {
        return false;
    }

    token[6] == b'Z' || token[6] == b'z'
}

fn parse_time_code(token: &[u8], parsed: &mut ParsedMetar) -> bool {
    let (v, end) = strtod(token, 0);
    if end == 0 {
        return false;
    }
    let mut time_code = v as u32;

    parsed.day_of_month = (time_code / 10000) as i32 as u8;
    time_code = time_code.wrapping_sub((parsed.day_of_month as u32).wrapping_mul(10000));
    parsed.hour = (time_code / 100) as i32 as u8;
    time_code = time_code.wrapping_sub((parsed.hour as u32).wrapping_mul(100));
    parsed.minute = time_code as u8;

    true
}

/// Detects a token with exactly 5 digits and MPS or KT at the end.
/// If the wind direction varies VRB is also valid.
fn detect_wind_token(token: &[u8]) -> bool {
    let length = token.len();

    if length != 8 && length != 7 {
        return false;
    }

    let tail = &token[5..];
    if !string_is_equal_ignore_case(tail, b"MPS") && !string_is_equal_ignore_case(tail, b"KT") {
        return false;
    }

    let variable = string_is_equal_ignore_case_n(token, b"VRB", 3);

    let from = if variable { 3 } else { 0 };
    for &c in &token[from..5] {
        if !is_digit_ascii(c) {
            return false;
        }
    }

    true
}

fn parse_wind(token: &[u8], parsed: &mut ParsedMetar) -> bool {
    // variable wind directions
    if string_is_equal_ignore_case_n(token, b"VRB", 3) {
        // parsing okay but don't provide wind
        return true;
    }

    let (v, end) = strtod(token, 0);
    if end == 0 {
        return false;
    }
    let mut wind_code = v as u32;

    let bearing = (wind_code / 100) as i32 as u32;
    wind_code = wind_code.wrapping_sub(bearing.wrapping_mul(100));

    let rest = &token[end.min(token.len())..];
    if string_is_equal_ignore_case(rest, b"MPS") {
        parsed.wind.norm = wind_code as f64;
    } else if string_is_equal_ignore_case(rest, b"KT") {
        parsed.wind.norm = to_sys_unit(wind_code as f64, Unit::Knots);
    } else {
        return false;
    }

    parsed.wind.bearing = Angle::degrees(bearing as f64);
    parsed.wind_available = true;
    true
}

/// Detects a CAVOK token
fn detect_cavok(token: &[u8]) -> bool {
    token.len() == 5 && string_is_equal_ignore_case(token, b"CAVOK")
}

/// Detects a token with exactly 4 digits
fn detect_visibility_token(token: &[u8]) -> bool {
    if token.len() != 4 {
        return false;
    }

    for &c in token {
        if !is_digit_ascii(c) {
            return false;
        }
    }

    true
}

fn parse_visibility(token: &[u8], parsed: &mut ParsedMetar) -> bool {
    let (v, end) = strtol(token, 0, 10);
    if end == 0 {
        return false;
    }
    parsed.visibility = v as u32;

    parsed.visibility_available = true;
    true
}

/// Detects a token with two pairs of two digits seperated by a slash.
/// If the temperatures are negative a 'M' is a valid prefix.
fn detect_temperatures_token(token: &[u8]) -> bool {
    let mut minus_possible = true;
    let mut divider_found = false;

    for &c in token {
        if is_digit_ascii(c) {
            continue;
        }

        if c == b'/' {
            divider_found = true;
            minus_possible = true;
            continue;
        }

        if minus_possible && (c == b'M' || c == b'm') {
            continue;
        }

        return false;
    }

    divider_found
}

/// ParseTemperature: liefert die Endposition (relativ zu `token`) oder None
fn parse_temperature(token: &[u8], temperature: &mut f64) -> Option<usize> {
    let negative = at(token, 0) == b'M' || at(token, 0) == b'm';
    let skip = if negative { 1 } else { 0 };

    let (v, end) = strtod(token, skip);
    if end == skip {
        return None;
    }
    let mut t = v as i32;

    if negative {
        t = t.wrapping_neg();
    }

    *temperature = celsius_to_kelvin(t as f64);
    Some(end)
}

fn parse_temperatures(token: &[u8], parsed: &mut ParsedMetar) -> bool {
    let mut pos = match parse_temperature(token, &mut parsed.temperature) {
        None => return false,
        Some(e) => e,
    };

    if at(token, pos) != b'/' {
        return false;
    }

    pos += 1;

    let rest = &token[pos.min(token.len())..];
    if parse_temperature(rest, &mut parsed.dew_point).is_none() {
        return false;
    }

    parsed.temperatures_available = true;
    true
}

/// Detects a token beginning with a 'T' and followed by 8 digits
fn detect_additional_temperatures_token(token: &[u8]) -> bool {
    if token.len() != 9 {
        return false;
    }

    if token[0] != b'T' && token[0] != b't' {
        return false;
    }

    for &c in &token[1..9] {
        if !is_digit_ascii(c) {
            return false;
        }
    }

    true
}

fn parse_additional_temperatures(token: &[u8], parsed: &mut ParsedMetar) -> bool {
    // Skip 'T'
    let token = &token[1..];

    let (temperature_code, end) = strtol(token, 0, 10);
    if end == 0 {
        return false;
    }

    let mut temperature = (temperature_code / 10000) as i32;
    let mut dew_point = (temperature_code - (temperature as i64) * 10000) as i32;

    if temperature >= 1000 {
        temperature = -temperature + 1000;
    }

    if dew_point >= 1000 {
        dew_point = -dew_point + 1000;
    }

    parsed.temperature = celsius_to_kelvin(temperature as f64 / 10.);
    parsed.dew_point = celsius_to_kelvin(dew_point as f64 / 10.);
    parsed.temperatures_available = true;
    true
}

/// Detects a token beginning with either 'Q' or 'A' and followed by 4 digits
#[allow(clippy::manual_range_contains)] // bitgleich zu C++: NaN-Verhalten von x<a||x>b
fn detect_qnh_token(token: &[u8]) -> bool {
    let length = token.len();
    let first = at(token, 0);

    // International style
    if first == b'Q' || first == b'q' {
        return length <= 5 && length >= 4;
    }

    // American style
    if first == b'A' || first == b'a' {
        return length == 5;
    }

    false
}

fn parse_qnh(token: &[u8], parsed: &mut ParsedMetar) -> bool {
    let first = at(token, 0);

    // International style (hPa)
    if first == b'Q' || first == b'q' {
        let (v, end) = strtod(token, 1);
        if end == 1 {
            return false;
        }
        let hpa = v as u32;

        parsed.qnh = AtmosphericPressure::hecto_pascal(hpa as f64);
        parsed.qnh_available = true;
        return true;
    }

    // American style (inHg)
    if first == b'A' || first == b'a' {
        let (v, end) = strtod(token, 1);
        if end == 1 {
            return false;
        }
        let inch_hg = v as u32;

        parsed.qnh = AtmosphericPressure::hecto_pascal(to_sys_unit(inch_hg as f64 / 100., Unit::InchMercury));
        parsed.qnh_available = true;
        return true;
    }

    false
}

/// METARParser::ParseLine
pub fn parse_line(content: &[u8], parsed: &mut ParsedMetar) -> bool {
    // Examples:
    // EDDL 231050Z 31007KT 9999 FEW020 SCT130 23/18 Q1013 NOSIG
    // METAR ETOU 231055Z AUTO 15004KT 9999 FEW130 27/19 A2993 RMK AO2 RAB1038E1048DZB1006E1011 SLP128 P0000 T02710189=
    // METAR KTTN 051853Z 04011KT 1/2SM VCTS SN FZFG BKN003 OVC010 M02/M02 A3006 RMK AO2 TSB40 SLP176 P0002 T10171017=

    let mut line = MetarLine::new(c_str(content));

    // Parse four-letter ICAO code
    while let Some(token) = line.next() {
        if detect_icao_code_token(token) {
            parsed.icao_code.assign(token);
            break;
        }
    }

    // Parse day of month, hour and minute
    let token = match line.next() {
        None => return false,
        Some(t) => t,
    };

    if !detect_time_code_token(token) {
        return false;
    }

    parse_time_code(token, parsed);

    // Parse Wind
    while let Some(token) = line.next() {
        if detect_wind_token(token) {
            if !parse_wind(token, parsed) {
                return false;
            }

            break;
        }
    }

    // Parse Visibility
    if let Some(token) = line.next() {
        if detect_visibility_token(token)
            && !parse_visibility(token, parsed) {
                return false;
            }

        if detect_cavok(token) {
            parsed.cavok = true;
        }
    }

    // Parse Temperatures
    while let Some(token) = line.next() {
        if detect_temperatures_token(token) {
            if !parse_temperatures(token, parsed) {
                return false;
            }

            break;
        }
    }

    // Parse QNH
    while let Some(token) = line.next() {
        if detect_qnh_token(token) {
            if !parse_qnh(token, parsed) {
                return false;
            }

            break;
        }
    }

    // Parse Temperatures
    while let Some(token) = line.next() {
        if detect_additional_temperatures_token(token) {
            if !parse_additional_temperatures(token, parsed) {
                return false;
            }

            break;
        }
    }

    true
}

fn parse_location(buffer: &[u8], parsed: &mut ParsedMetar) -> bool {
    // 51-18N 006-46E
    let mut p = 0usize;
    let (lat_deg, e) = parse_unsigned(&buffer[p..], 10);
    p += e;

    if at(buffer, p) != b'-' {
        return false;
    }
    p += 1;

    let (lat_min, e) = parse_unsigned(&buffer[p.min(buffer.len())..], 10);
    p += e;

    let mut lat_sec = 0;
    if at(buffer, p) == b'-' {
        p += 1;
        let (v, e) = parse_unsigned(&buffer[p.min(buffer.len())..], 10);
        lat_sec = v;
        p += e;
    }

    let north;
    let c = at(buffer, p);
    if c == b'N' || c == b'n' {
        north = true;
    } else if c == b'S' || c == b's' {
        north = false;
    } else {
        return false;
    }
    p += 1;

    if at(buffer, p) != b' ' {
        return false;
    }
    p += 1;

    let (lon_deg, e) = parse_unsigned(&buffer[p.min(buffer.len())..], 10);
    p += e;

    if at(buffer, p) != b'-' {
        return false;
    }
    p += 1;

    let (lon_min, e) = parse_unsigned(&buffer[p.min(buffer.len())..], 10);
    p += e;

    let mut lon_sec = 0;
    if at(buffer, p) == b'-' {
        p += 1;
        let (v, e) = parse_unsigned(&buffer[p.min(buffer.len())..], 10);
        lon_sec = v;
        p += e;
    }

    let east;
    let c = at(buffer, p);
    if c == b'E' || c == b'e' {
        east = true;
    } else if c == b'W' || c == b'w' {
        east = false;
    } else {
        return false;
    }

    let mut location = GeoPoint::zero();
    location.latitude = Angle::from_dms(lat_deg, lat_min, lat_sec, false);
    location.longitude = Angle::from_dms(lon_deg, lon_min, lon_sec, false);

    if !north {
        location.latitude.flip();
    }

    if !east {
        location.longitude.flip();
    }

    parsed.location = location;
    parsed.location_available = true;
    true
}

/// METARParser::ParseDecoded
pub fn parse_decoded(decoded: &[u8], parsed: &mut ParsedMetar) {
    // Duesseldorf, Germany (EDDL) 51-18N 006-46E 41M
    // Nov 04, 2011 - 07:50 PM EDT / 2011.11.04 2350 UTC

    let s = c_str(decoded);
    let opening_brace = s.iter().position(|&b| b == b'(');
    let closing_brace = s.iter().position(|&b| b == b')');
    let line_break = s.iter().position(|&b| b == b'\n');

    let (opening_brace, closing_brace, line_break) = match (opening_brace, closing_brace, line_break) {
        (Some(o), Some(c), Some(l)) if o < l && c < l => (o, c, l),
        _ => return,
    };
    let _ = line_break;

    // `ob` darf wie im Original einen Schritt vor den Anfang laufen (-1)
    let mut ob = opening_brace as isize;
    while ob >= 0 && (s[ob as usize] == b'(' || s[ob as usize] == b' ') {
        ob -= 1;
    }

    let name_length = (ob + 1) as usize;
    if name_length > 0 {
        parsed.name.assign(&s[..name_length]);
        parsed.name_available = true;
    }

    let mut cb = closing_brace;
    loop {
        cb += 1;
        if at(s, cb) != b' ' {
            break;
        }
    }

    parse_location(&s[cb.min(s.len())..], parsed);
}

/// METARParser::Parse
pub fn parse(metar: &Metar, parsed: &mut ParsedMetar) -> bool {
    parsed.reset();

    if !metar.decoded.is_empty() {
        parse_decoded(metar.decoded.c_str(), parsed);
    }

    parse_line(metar.content.c_str(), parsed)
}
