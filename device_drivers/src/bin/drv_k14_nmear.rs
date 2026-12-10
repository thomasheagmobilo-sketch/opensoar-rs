// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Prüftreiber k14 (NMEAReader), Rust-Seite; Zeilenformat siehe vergleich/drv_k14_nmear.cpp.
mod k14_common;
use device_drivers::nmea_reader::PortNmeaReader;
use device_drivers::port::{TimeoutClock, MS};
use k14_common::*;
use std::io::BufRead;

fn main() {
    let stdin = std::io::stdin();
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let t: Vec<&str> = line.split_whitespace().collect();
        if t.len() < 5 {
            println!("BAD");
            continue;
        }
        let mut port = new_port(t[1], t[3], t[4]);
        let mut env = new_env(t[2]);
        let mut res = String::new();
        let mut exc = String::from("-");
        let av;
        {
            let mut reader = PortNmeaReader::new(&mut port, &mut env);
            for c in &t[5..] {
                if !res.is_empty() {
                    res.push(';');
                }
                let ms = |s: &str| -> i64 { s.parse::<i64>().unwrap_or(0) * MS };
                let r = if let Some(m) = c.strip_prefix('r') {
                    reader.read_line(TimeoutClock::new(ms(m)))
                } else if let Some(m) = c.strip_prefix('e') {
                    let p = m.find(':').unwrap();
                    reader.expect_line(&unhex(&m[..p]), TimeoutClock::new(ms(&m[p + 1..])))
                } else {
                    reader.flush();
                    res.push('F');
                    continue;
                };
                match run(r, &mut exc) {
                    Some(Some(l)) => {
                        res.push('L');
                        res.push_str(&hexs(&l));
                    }
                    Some(None) => res.push('N'),
                    None => {
                        res.push('!');
                        break;
                    }
                }
            }
            av = reader.available();
        }
        res.push_str(&format!(" AV:{}", av));
        println!("{}", tail(&res, &exc, &port, &env));
    }
}
