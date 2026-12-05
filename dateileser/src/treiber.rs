// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Gemeinsame Hilfen der Prüftreiber (bin/drv_k2_*.rs): Hex-Kodierung der Textargumente und Ausgabe.

pub fn h(s: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(s, 16).unwrap_or(0))
}

pub fn d(x: f64) -> String {
    format!("{:016x}", x.to_bits())
}

/// Textargument: Hex der Bytes, "-" = leer
pub fn txt(s: &str) -> Vec<u8> {
    if s == "-" {
        return Vec::new();
    }
    (0..s.len() / 2).map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap_or(0)).collect()
}

pub fn hx(b: &[u8]) -> String {
    if b.is_empty() {
        return "-".to_string();
    }
    let mut s = String::with_capacity(b.len() * 2);
    for c in b {
        s.push_str(&format!("{:02x}", c));
    }
    s
}

/// atoll
pub fn atoll(s: &str) -> i64 {
    profile_core::number_parser::strtol(s.as_bytes(), 0, 10).0
}
