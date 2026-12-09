// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k2d_polyline.cpp (gleiches Zeilenprotokoll).
use geo_core::GeoPoint;
use std::io::{self, BufRead, Write};
use taskdateien::polyline::*;

fn txt(s: &str) -> Vec<u8> {
    if s == "-" {
        return Vec::new();
    }
    (0..s.len() / 2).map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap_or(0)).collect()
}

fn dd(x: f64) -> String {
    format!("{:016x}", x.to_bits())
}

fn p(g: &GeoPoint) -> String {
    format!("{},{}", dd(g.longitude.native_value()), dd(g.latitude.native_value()))
}

fn main() {
    let stdin = io::stdin();
    let mut out = io::BufWriter::new(io::stdout());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let (cmd, arg) = match line.find(' ') {
            Some(i) => (&line[..i], &line[i + 1..]),
            None => (&line[..], "-"),
        };
        let data = txt(arg);
        let mut sv: &[u8] = &data;
        let r: Result<String, String> = match cmd {
            "int" => read_polyline_int(&mut sv).map(|v| format!("OK {} rest={}", v, sv.len())),
            "geo" => read_polyline_geo_point(&mut sv).map(|g| format!("OK {} rest={}", p(&g), sv.len())),
            "lonlat" => read_polyline_lon_lat(&mut sv).map(|g| format!("OK {} rest={}", p(&g), sv.len())),
            "decode" => decode_polyline(sv).map(|v| {
                let mut s = format!("OK {}", v.len());
                for g in &v {
                    s.push(' ');
                    s.push_str(&p(g));
                }
                s
            }),
            _ => Ok("?".to_string()),
        };
        match r {
            Ok(s) => writeln!(out, "{}", s).unwrap(),
            Err(e) => writeln!(out, "EX {}", e).unwrap(),
        }
    }
}
