// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k2c_luftraum.cpp (gleiches Zeilenprotokoll).
//
// Eingabe je Zeile:
//   file <hex der Dateibytes|->           ParseAirspaceFile auf die Bytes
//   vis cls typ bA bF bG bR tA tF tG tR modus clip rand hoehe agl anzeige(47 mal 0/1)
//   rd <hex>                              RadioFrequency::Parse (kHz)
use engine_airspace::abstract_airspace::{AbstractAirspace, Shape};
use engine_airspace::airspaces::Airspaces;
use engine_airspace::altitude::AirspaceAltitude;
use engine_airspace::class::AirspaceClass;
use engine_airspace::AirspaceActivity;
use engine_glide::AltitudeState;
use geo_core::{AltitudeReference, GeoPoint};
use luftraumleser::airspace_parser::{ParseError, ParsedAirspace, parse_airspace_file_collect};
use luftraumleser::predicates::*;
use luftraumleser::radio_parse::radio_frequency_parse;
use math_core::Angle;
use profile_core::line_reader::BufferedReader;
use std::cell::RefCell;
use std::io::{self, BufRead, Write};
use std::rc::Rc;

fn h(s: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(s, 16).unwrap_or(0))
}

fn d(x: f64) -> String {
    format!("{:016x}", x.to_bits())
}

fn txt(s: &str) -> Vec<u8> {
    if s == "-" {
        return Vec::new();
    }
    (0..s.len() / 2).map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap_or(0)).collect()
}

fn hx(b: &[u8]) -> String {
    if b.is_empty() {
        return "-".to_string();
    }
    b.iter().map(|c| format!("{:02x}", c)).collect()
}

fn alt(a: &AirspaceAltitude) -> String {
    format!("{},{},{},{}", d(a.altitude), d(a.flight_level), d(a.altitude_above_terrain), a.reference as i32)
}

fn gp(p: &GeoPoint) -> String {
    format!("{},{}", d(p.longitude.native_value()), d(p.latitude.native_value()))
}

fn class_from(i: i32) -> AirspaceClass {
    AirspaceClass::ALL[i as usize]
}

fn reference_from(i: i32) -> AltitudeReference {
    match i {
        0 => AltitudeReference::AGL,
        1 => AltitudeReference::MSL,
        _ => AltitudeReference::STD,
    }
}

fn dump(p: &ParsedAirspace, out: &mut String) {
    let a = p.airspace.borrow();
    out.push_str(&format!(" [{} {} {} {} {} {} ", a.get_class() as i32, a.get_type() as i32, hx(&p.name), alt(a.get_base()), alt(a.get_top()), { let f = a.get_radio_frequency(); if f.is_defined() { f.get_kilo_hertz() } else { 0 } }));
    for day in 0..7i8 {
        out.push(if a.days_of_operation.matches(AirspaceActivity::from_day_of_week(day)) { '1' } else { '0' });
    }
    match a.get_shape() {
        Shape::Circle { center, radius } => out.push_str(&format!(" C {} {}", gp(&center), d(radius))),
        Shape::Polygon => {
            let pts = &a.get_points().points;
            out.push_str(&format!(" P {}", pts.len()));
            for pt in pts {
                out.push(' ');
                out.push_str(&gp(&pt.location));
            }
        }
    }
    out.push(']');
}

fn file(bytes: &[u8], out: &mut String) {
    let mut airspaces = Airspaces::new();
    let mut collected: Vec<ParsedAirspace> = Vec::new();
    let mut reader = BufferedReader::new(bytes);
    let r = parse_airspace_file_collect(&mut airspaces, &mut reader, &mut collected);
    match r {
        Ok(()) => out.push_str("OK - -"),
        Err(e) => {
            let tag = match e {
                ParseError::Commit { .. } => "ERRC",
                ParseError::Line { .. } => "ERRL",
                ParseError::UnknownFileType => "ERRU",
                ParseError::FinalCommit(_) => "ERRF",
            };
            let nested = match e.nested() {
                Some(n) => hx(n.as_bytes()),
                None => "-".to_string(),
            };
            out.push_str(&format!("{} {} {}", tag, hx(&e.what()), nested));
        }
    }
    out.push_str(&format!(" N={}", collected.len()));
    for p in &collected {
        dump(p, out);
    }
}

fn vis(t: &[&str], out: &mut String) {
    let n = |i: usize| -> i64 { t[i].parse::<i64>().unwrap_or(0) };
    let cls = class_from(n(1) as i32);
    let typ = class_from(n(2) as i32);
    let base = AirspaceAltitude { altitude: h(t[3]), flight_level: h(t[4]), altitude_above_terrain: h(t[5]), reference: reference_from(n(6) as i32) };
    let top = AirspaceAltitude { altitude: h(t[7]), flight_level: h(t[8]), altitude_above_terrain: h(t[9]), reference: reference_from(n(10) as i32) };
    let mode = match n(11) {
        0 => AirspaceDisplayMode::ALLON,
        1 => AirspaceDisplayMode::CLIP,
        2 => AirspaceDisplayMode::AUTO,
        3 => AirspaceDisplayMode::ALLBELOW,
        4 => AirspaceDisplayMode::INSIDE,
        _ => AirspaceDisplayMode::ALLOFF,
    };
    let clip = n(12) as u32;
    let margin = n(13) as u32;
    let state = AltitudeState { altitude: h(t[14]), working_band_fraction: 0.0, altitude_agl: h(t[15]) };
    let classes: Vec<AirspaceClassRendererSettings> = t[16].bytes().map(|c| AirspaceClassRendererSettings { display: c == b'1' }).collect();
    let rs = AirspaceRendererSettings { classes, altitude_mode: mode, clip_altitude: clip };
    let cs = AirspaceComputerSettings { altitude_warning_margin: margin };
    let mut a = AbstractAirspace::new_circle(GeoPoint::new(Angle::degrees(0.0), Angle::degrees(0.0)), 1000.0);
    a.set_properties(String::new(), cls, typ, base, top);
    let p = Rc::new(RefCell::new(a));
    out.push_str(&format!(
        "{} {} {} {}",
        is_airspace_type_visible(&p, &rs) as i32,
        is_airspace_altitude_visible(&p, &state, &cs, &rs) as i32,
        airspace_visibility(&p, &state, &cs, &rs) as i32,
        active_airspace_predicate(None, &p) as i32
    ));
}

fn main() {
    let stdin = io::stdin();
    let mut so = io::stdout().lock();
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        if line.is_empty() {
            let _ = writeln!(so);
            continue;
        }
        let t: Vec<&str> = line.split(' ').collect();
        let mut out = String::new();
        match t[0] {
            "file" => file(&txt(t[1]), &mut out),
            "vis" => vis(&t, &mut out),
            "rd" => { let f = radio_frequency_parse(&txt(t[1])); out.push_str(&format!("{}", if f.is_defined() { f.get_kilo_hertz() } else { 0 })) },
            _ => out.push_str("?"),
        }
        let _ = writeln!(so, "{}", out);
    }
}
