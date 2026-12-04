// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Weather/NOAAFormatter.cpp/.hpp
//! Die Texte laufen im Original durch `_()`/gettext; ohne Übersetzungskatalog (wie die App ohne .mo) ist das
//! die Identität und wird hier genauso behandelt.

use crate::formatter_units::{
    format_user_distance_smart, format_user_pressure, format_user_temperature, format_user_wind_speed,
};
use crate::metar::ParsedMetar;
use crate::noaa_store::Item;
use crate::static_string::StaticString;
use profile_core::cstr::at;

/// DEG = "°" (UTF-8)
const DEG: &[u8] = "\u{b0}".as_bytes();

/// class NOAALineSplitter
struct NoaaLineSplitter<'a> {
    text: &'a [u8],
    start: Option<usize>,
}

impl<'a> NoaaLineSplitter<'a> {
    fn new(text: &'a [u8]) -> Self {
        Self { text, start: Some(0) }
    }

    fn has_next(&self) -> bool {
        match self.start {
            None => false,
            Some(s) => at(self.text, s) != 0,
        }
    }

    /// Next(): (Anfang, Länge)
    fn next(&mut self) -> (usize, usize) {
        let line_start = self.start.unwrap();

        // Search for next line break
        match self.text[line_start..].iter().position(|&b| b == b'\n') {
            None => {
                // if no line break was found
                self.start = None;
                (line_start, self.text.len() - line_start)
            }
            Some(i) => {
                self.start = Some(line_start + i + 1);
                (line_start, i)
            }
        }
    }
}

fn check_title(title: &[u8], check: &[u8]) -> bool {
    check.len() == title.len() && title == check
}

fn cat(parts: &[&[u8]]) -> Vec<u8> {
    let mut v = Vec::new();
    for p in parts {
        v.extend_from_slice(p);
    }
    v
}

/// FormatDecodedMETARLine
fn format_decoded_metar_line(text: &[u8], line_start: usize, length: usize, parsed: &ParsedMetar, output: &mut Vec<u8>) -> bool {
    let line = &text[line_start..line_start + length];
    let end = line_start + length;

    let colon = match line.iter().position(|&b| b == b':') {
        None => return false,
        Some(c) => c,
    };

    let title_length = colon;
    if title_length == 0 {
        return false;
    }

    let mut value = line_start + colon + 1;
    while at(text, value) == b' ' {
        value += 1;
    }

    let value_length = end - value;
    let value_bytes = &text[value..value + value_length];
    let title = &line[..title_length];

    if check_title(title, b"Wind") {
        let mut buffer = StaticString::<256>::new();

        if !parsed.wind_available {
            buffer.format(b"Wind: ");
            buffer.append(value_bytes);
        } else {
            let deg = format!("{:.0}", parsed.wind.bearing.degrees_value());
            let spd = format_user_wind_speed(parsed.wind.norm, true, true);
            buffer.format(&cat(&[b"Wind: ", deg.as_bytes(), DEG, b" ", &spd]));
        }
        output.extend_from_slice(buffer.c_str());
        output.push(b'\n');
        return true;
    }

    if check_title(title, b"Temperature") {
        let mut buffer = StaticString::<256>::new();

        if !parsed.temperatures_available {
            buffer.format(b"Temperature: ");
            buffer.append(value_bytes);
        } else {
            let t = trunc15(format_user_temperature(parsed.temperature, true));
            buffer.format(&cat(&[b"Temperature: ", &t]));
        }
        output.extend_from_slice(buffer.c_str());
        output.push(b'\n');
        return true;
    }

    if check_title(title, b"Dew Point") {
        let mut buffer = StaticString::<256>::new();

        if !parsed.temperatures_available {
            buffer.format(b"Dew Point: ");
            buffer.append(value_bytes);
        } else {
            let t = trunc15(format_user_temperature(parsed.dew_point, true));
            buffer.format(&cat(&[b"Dew Point: ", &t]));
        }
        output.extend_from_slice(buffer.c_str());
        output.push(b'\n');
        return true;
    }

    if check_title(title, b"Pressure (altimeter)") {
        let mut buffer = StaticString::<256>::new();

        if !parsed.qnh_available {
            buffer.format(b"Pressure: ");
            buffer.append(value_bytes);
        } else {
            let p = trunc15(format_user_pressure(parsed.qnh, true));
            buffer.format(&cat(&[b"Pressure: ", &p]));
        }
        output.extend_from_slice(buffer.c_str());
        output.push(b'\n');
        return true;
    }

    if check_title(title, b"Visibility") {
        let mut buffer = StaticString::<256>::new();

        buffer.format(b"Visibility: ");
        if !parsed.visibility_available {
            buffer.append(value_bytes);
        } else if parsed.visibility >= 9999 {
            let d = format_user_distance_smart(10000., true, 0., 100.);
            buffer.append_format(&cat(&[b"more than ", &d]));
        } else {
            let d = format_user_distance_smart(parsed.visibility as f64, true, 0., 100.);
            buffer.append(&d);
        }
        output.extend_from_slice(buffer.c_str());
        output.push(b'\n');
        return true;
    }

    if check_title(title, b"Sky conditions") {
        let mut buffer = StaticString::<256>::new();
        buffer.format(b"Sky Conditions: ");

        let mut v = StaticString::<64>::new();
        v.assign(value_bytes);

        buffer.append(v.c_str());

        output.extend_from_slice(buffer.c_str());
        output.push(b'\n');
        return true;
    }

    if check_title(title, b"Weather") {
        let mut buffer = StaticString::<256>::new();
        buffer.format(b"Weather: ");

        let mut v = StaticString::<64>::new();
        v.assign(value_bytes);

        buffer.append(v.c_str());

        output.extend_from_slice(buffer.c_str());
        output.push(b'\n');
        return true;
    }

    let mut t = StaticString::<64>::new();
    t.assign(title);

    let mut buffer = StaticString::<256>::new();
    buffer.format(&cat(&[t.c_str(), b": "]));
    buffer.append(value_bytes);

    output.extend_from_slice(buffer.c_str());
    output.push(b'\n');

    true
}

/// char[16]-Puffer: das Original schreibt mit sprintf ohne Prüfung; die Prüfstücke bleiben unter 16 Byte,
/// die Kürzung gilt nur als Schutz (UB wird nicht nachgebildet).
fn trunc15(mut v: Vec<u8>) -> Vec<u8> {
    v.truncate(15);
    v
}

/// FormatDecodedMETAR
fn format_decoded_metar(metar: &crate::metar::Metar, parsed: &ParsedMetar, output: &mut Vec<u8>) {
    let text = metar.decoded.c_str();

    let mut lines = NoaaLineSplitter::new(text);
    let mut i = 0u32;
    while lines.has_next() {
        let (first, len) = lines.next();

        if i == 0 {
            // Try to provide a new title line
            if parsed.name_available {
                let mut buffer = StaticString::<256>::new();
                buffer.format(&cat(&[b"METAR for ", parsed.name.c_str(), b":"]));
                output.extend_from_slice(buffer.c_str());
                output.push(b'\n');
            } else {
                output.extend_from_slice(&text[first..first + len]);
            }

            output.push(b'\n');
        } else if i == 1 {
            // ignore second line and continue without line break
        } else if !format_decoded_metar_line(text, first, len, parsed, output) {
            output.extend_from_slice(&text[first..first + len]);
            output.push(b'\n');
        }

        i += 1;
    }
}

/// NOAAFormatter::Format
pub fn format(station: &Item) -> Vec<u8> {
    let mut output = Vec::with_capacity(2048);

    if !station.metar_available {
        output.extend_from_slice(b"No METAR available!");
    } else {
        if station.parsed_metar_available {
            format_decoded_metar(&station.metar, &station.parsed_metar, &mut output);
        } else {
            output.extend_from_slice(station.metar.decoded.c_str());
        }

        output.extend_from_slice(b"\n\n");
        output.extend_from_slice(station.metar.content.c_str());
    }

    output.extend_from_slice(b"\n\n");

    if !station.taf_available {
        output.extend_from_slice(b"No TAF available!");
    } else {
        output.extend_from_slice(station.taf.content.c_str());
    }

    output
}
