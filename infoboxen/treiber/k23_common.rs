// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Gemeinsamer Teil der k23-Content-Treiber (Rust), Gegenstück zu vergleich/k23_common.hpp + k23_main.hpp.
// Zeile = 11 Einheiten, Funktionsname, dann Paare "<schluessel> <hexwert>". Ausgabe: Titel Wert Kommentar (Hex) Einheit Farben custom.
#![allow(dead_code)]
use basis_core::units::units as un;
use basis_core::{Unit, UnitSetting};
use computer::settings::ComputerSettings;
use computer::state::{DerivedInfo, MoreData};
use infoboxen::data::InfoBoxData;
use nmea::validity::Validity;
use std::io::{BufRead, Write};

pub struct Ctx {
    pub basic: MoreData,
    pub calc: DerivedInfo,
    pub settings: ComputerSettings,
}

pub fn d(v: u64) -> f64 {
    f64::from_bits(v)
}
pub fn val(v: &mut Validity, on: u64) {
    v.last = u32::from(on != 0);
}

fn hx(s: &[u8]) -> String {
    if s.is_empty() { "-".to_string() } else { s.iter().map(|b| format!("{:02x}", b)).collect() }
}

pub fn run(apply: fn(&mut Ctx, &str, u64) -> bool, exec: fn(&mut Ctx, &str, &mut InfoBoxData) -> bool) {
    let stdin = std::io::stdin();
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let t: Vec<&str> = line.split_whitespace().collect();
        if t.is_empty() {
            continue;
        }
        let a: Vec<u8> = t[..11].iter().map(|x| x.parse().unwrap()).collect();
        let u = |i: usize| Unit::from_u8(a[i]);
        un::set_config(UnitSetting::new(u(0), u(1), u(2), u(3), u(4), u(5), u(6), u(7), u(8), u(9), u(10)));
        let mut c = Ctx { basic: MoreData::zeroed(), calc: DerivedInfo::zeroed(), settings: ComputerSettings::zeroed() };
        for p in t[12..].chunks(2) {
            let v = u64::from_str_radix(p[1], 16).unwrap();
            if !apply(&mut c, p[0], v) {
                writeln!(out, "FEHLER Schluessel {}", p[0]).unwrap();
                return;
            }
        }
        let mut data = InfoBoxData::default();
        if !exec(&mut c, t[11], &mut data) {
            writeln!(out, "FEHLER Funktion {}", t[11]).unwrap();
            return;
        }
        writeln!(
            out,
            "{} {} {} {} {} {} {} {}",
            hx(data.title.get()),
            hx(data.value.get()),
            hx(data.comment.get()),
            data.value_unit as i32,
            data.title_color,
            data.value_color,
            data.comment_color,
            data.custom
        )
        .unwrap();
    }
}
