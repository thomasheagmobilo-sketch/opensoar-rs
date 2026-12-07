// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber k8_team (Rust-Seite); Format siehe vergleich/drv_k8_team.cpp.
use geo_core::GeoPoint;
use math_core::Angle;
use std::fmt::Write as _;
use std::io::{BufRead, Write};
use wegpunkte::settings::TeamCodeSettings;

fn x(s: &str) -> u64 {
    if s.is_empty() { 0 } else { u64::from_str_radix(s, 16).unwrap_or(0) }
}
fn h(s: &str) -> f64 {
    f64::from_bits(x(s))
}
fn d(o: &mut String, v: f64) {
    let _ = write!(o, "{:x}", v.to_bits());
}
fn u(o: &mut String, v: u64) {
    let _ = write!(o, "{:x}", v);
}
fn txt(s: &str) -> Vec<u8> {
    let mut r = Vec::new();
    if s == "-" {
        return r;
    }
    let mut i = 0;
    while i + 2 <= s.len() {
        r.push(u8::from_str_radix(&s[i..i + 2], 16).unwrap_or(0));
        i += 2;
    }
    r
}
fn raw(o: &mut String, p: &[u8]) {
    for b in p {
        let _ = write!(o, "{:02x}", b);
    }
}
fn dump(o: &mut String, s: &TeamCodeSettings) {
    u(o, s.team_code_reference_waypoint as u32 as u64); o.push(' ');
    raw(o, &s.team_flarm_callsign); o.push(' ');
    raw(o, &s.team_code.code); o.push(' ');
    u(o, s.team_code.is_defined() as u64); o.push(' ');
    u(o, (s.team_flarm_id != 0) as u64);
}

fn main() {
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    let mut w = std::io::BufWriter::new(stdout.lock());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let mut o = String::new();
        let mut ts = TeamCodeSettings::with_reference_waypoint(0);
        for opfull in line.split_whitespace() {
            let mut parts = opfull.split(':');
            let op = parts.next().unwrap_or("");
            let a: Vec<&str> = parts.collect();
            let arg = |i: usize| -> &str { a.get(i).copied().unwrap_or("") };
            match op {
                "tn" => {
                    ts = TeamCodeSettings::default();
                    dump(&mut o, &ts);
                }
                "tk" => {
                    ts.team_code.clear();
                    dump(&mut o, &ts);
                }
                "tc" => {
                    ts.team_code.update_code(&txt(arg(0)));
                    dump(&mut o, &ts);
                }
                "tu" => {
                    ts.team_code.update(Angle::native(h(arg(0))), h(arg(1)));
                    dump(&mut o, &ts);
                }
                "tg" => {
                    d(&mut o, ts.team_code.get_bearing().native_value()); o.push(' ');
                    d(&mut o, ts.team_code.get_range()); o.push(' ');
                    u(&mut o, ts.team_code.is_defined() as u64); o.push(' ');
                    raw(&mut o, ts.team_code.get_code());
                }
                "tl" => {
                    let r = GeoPoint { longitude: Angle::native(h(arg(0))), latitude: Angle::native(h(arg(1))) };
                    let l = ts.team_code.get_location(r);
                    d(&mut o, l.longitude.native_value()); o.push(' ');
                    d(&mut o, l.latitude.native_value());
                }
                "ts" => {
                    ts.set_defaults();
                    dump(&mut o, &ts);
                }
                "tf" => {
                    let id = x(arg(0)) as u32;
                    let name = txt(arg(1));
                    let nul = arg(1) == ".";
                    ts.track_flarm(id, if nul { None } else { Some(&name) });
                    dump(&mut o, &ts); o.push(' ');
                    u(&mut o, (ts.team_flarm_id == id) as u64); o.push(' ');
                    u(&mut o, ts.team_flarm_id as u64);
                }
                "tr" => {
                    ts.team_code_reference_waypoint = x(arg(0)) as u32 as i32;
                    dump(&mut o, &ts);
                }
                _ => o.push('?'),
            }
            o.push(' ');
        }
        let _ = writeln!(w, "{}", o);
    }
    let _ = w.flush();
}
