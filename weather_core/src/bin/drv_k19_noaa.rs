// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k19_noaa.cpp (gleiches Zeilenprotokoll).
use std::io::{self, BufRead, Write};

use basis_core::{BrokenDate, BrokenDateTime, BrokenTime};
use weather_core::noaa_downloader::{metar_url, parse_date_time, parse_decoded_date_time, parse_metar_response, parse_taf_response, taf_url};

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
    let mut s = String::with_capacity(b.len() * 2);
    for c in b {
        s.push_str(&format!("{:02x}", c));
    }
    s
}
fn hv(b: &[u8]) -> String {
    if b.len() <= 300 {
        return hx(b);
    }
    let mut hh: u64 = 1469598103934665603;
    for &c in b {
        hh ^= c as u64;
        hh = hh.wrapping_mul(1099511628211);
    }
    format!("L{}:{:016x}", b.len(), hh)
}
fn dt(d: &BrokenDateTime) -> String {
    format!("{} {} {} {} {} {}", d.date.year, d.date.month, d.date.day, d.time.hour, d.time.minute, d.time.second)
}
fn pre() -> BrokenDateTime {
    BrokenDateTime { date: BrokenDate { year: 1111, month: 11, day: 11, day_of_week: 0 }, time: BrokenTime { hour: 11, minute: 11, second: 11 } }
}
/// Text bis zum ersten NUL (C-String)
fn cstr(b: &[u8]) -> Vec<u8> {
    let n = b.iter().position(|&c| c == 0).unwrap_or(b.len());
    b[..n].to_vec()
}

fn main() {
    let stdin = io::stdin();
    let mut out = io::BufWriter::new(io::stdout());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let f: Vec<&str> = line.split(' ').collect();
        if f.is_empty() || f[0].is_empty() {
            continue;
        }
        let c = f[0];
        let mut o = format!("{} ", c);
        if c == "metar" || c == "taf" {
            let now: i64 = f[1].parse().unwrap_or(0);
            let code = cstr(&txt(f[2]));
            let body = txt(f[3]);
            let fail = f.len() > 4 && f[4] == "1";
            let url = if c == "metar" { metar_url(&code) } else { taf_url(&code) };
            let res: Result<String, &'static str> = if fail {
                Err("net")
            } else if c == "metar" {
                parse_metar_response(&body, now)
                    .map(|m| format!("OK {} {} {}", dt(&m.last_update), hv(m.content.c_str()), hv(m.decoded.c_str())))
            } else {
                parse_taf_response(&body, now).map(|t| format!("OK {} {}", dt(&t.last_update), hv(t.content.c_str())))
            };
            match res {
                Ok(s) => o += &s,
                Err(e) => o += &format!("E {}", hx(e.as_bytes())),
            }
            o += &format!(" | {};", hv(&[b"GET ".as_slice(), &url, b"||"].concat()));
        } else if c == "pdt" {
            let mut b = cstr(&txt(f[1]));
            b.push(0);
            let mut d = pre();
            let q = parse_date_time(&b, 0, &mut d);
            o += &format!("{} {}", q, dt(&d));
        } else if c == "pdd" {
            let mut b = cstr(&txt(f[1]));
            b.push(0);
            let mut d = pre();
            let r = parse_decoded_date_time(&b, 0, &mut d);
            o += &format!("{} {}", r as i32, dt(&d));
        }
        o.push('\n');
        out.write_all(o.as_bytes()).unwrap();
    }
}
