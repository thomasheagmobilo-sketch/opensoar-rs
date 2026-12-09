// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k20_glue.cpp (Welle k20): ReadAirspace mit Textquellen.
//
// Eingabe je Zeile:  glue <Runden> {<QNH hex> <Quelle1> <Quelle2> <Quelle3>}*
// Quelle: N fehlt, ! unlesbar, - leerer Text, sonst Hex der Bytes. Alle Runden gehen in dieselbe Airspaces.
use basis_core::AtmosphericPressure;
use engine_airspace::abstract_airspace::{AbstractAirspace, Shape};
use engine_airspace::airspaces::Airspaces;
use engine_airspace::altitude::AirspaceAltitude;
use engine_airspace::AirspaceActivity;
use geo_core::GeoPoint;
use luftraumleser::airspace_glue::{AirspaceSource, read_airspace};
use luftraumleser::airspace_parser::ParseError;
use std::io::{self, BufRead, Write};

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

// siehe vergleich/drv_k20_glue.cpp: Name mit U+FFFD (ungültiges UTF-8 im Original) wird als "!" ausgegeben
fn name_out(n: &str) -> String {
    if n.contains('\u{FFFD}') { "!".to_string() } else { hx(n.as_bytes()) }
}

fn dump(a: &AbstractAirspace, out: &mut String) {
    out.push_str(&format!(" [{} {} {} {} {} {} ", a.get_class() as i32, a.get_type() as i32, name_out(a.get_name()), alt(a.get_base()), alt(a.get_top()), { let f = a.get_radio_frequency(); if f.is_defined() { f.get_kilo_hertz() } else { 0 } }));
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

fn outcome_text(o: &Option<Result<(), Option<ParseError>>>) -> String {
    match o {
        None => "-".to_string(),
        Some(Ok(())) => "ok".to_string(),
        Some(Err(None)) => "U".to_string(),
        Some(Err(Some(e))) => {
            let tag = match e {
                ParseError::Commit { .. } => "EC",
                ParseError::Line { .. } => "EL",
                ParseError::UnknownFileType => "EU",
                ParseError::FinalCommit(_) => "EF",
            };
            let nested = match e.nested() {
                Some(n) => hx(n.as_bytes()),
                None => "-".to_string(),
            };
            let nested = if let ParseError::FinalCommit(_) = e { "-".to_string() } else { nested };
            format!("{}:{}:{}", tag, hx(&e.what()), nested)
        }
    }
}

fn glue(t: &[&str], out: &mut String) {
    let mut airspaces = Airspaces::new();
    let rounds: usize = t[1].parse().unwrap_or(0);
    let mut k = 2;
    for r in 0..rounds {
        let press = h(t[k]);
        k += 1;
        let texts: Vec<Option<Vec<u8>>> = (0..3)
            .map(|i| {
                let tok = t[k + i];
                if tok == "N" || tok == "!" { None } else { Some(txt(tok)) }
            })
            .collect();
        let sources: Vec<AirspaceSource> = (0..3)
            .map(|i| match t[k + i] {
                "N" => AirspaceSource::Absent,
                "!" => AirspaceSource::Unreadable,
                _ => AirspaceSource::Text(texts[i].as_deref().unwrap()),
            })
            .collect();
        k += 3;
        let (ok, oc) = read_airspace(&mut airspaces, AtmosphericPressure::hecto_pascal(press), &sources);
        let all = airspaces.query_all();
        out.push_str(&format!(
            "{}OK={} S={},{},{} SZ={} E={} N={}",
            if r > 0 { " | " } else { "" },
            ok as i32,
            outcome_text(&oc[0]),
            outcome_text(&oc[1]),
            outcome_text(&oc[2]),
            airspaces.get_size(),
            airspaces.is_empty() as i32,
            all.len()
        ));
        for i in &all {
            dump(&i.get_airspace().borrow(), out);
        }
    }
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
            "glue" => glue(&t, &mut out),
            _ => out.push('?'),
        }
        let _ = writeln!(so, "{}", out);
    }
}
