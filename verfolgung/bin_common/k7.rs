// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

#![allow(dead_code)]
//! Gemeinsame Hilfen der k7-Treiber (Zeilenformat siehe vergleich/gen_k7_*.py).

use geo_core::GeoPoint;
use math_core::Angle;

pub fn hd(s: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(s, 16).unwrap())
}

pub fn dbits(d: f64) -> String {
    format!("{:016x}", d.to_bits())
}

pub fn hex(b: &[u8]) -> String {
    if b.is_empty() {
        return "-".to_string();
    }
    b.iter().map(|x| format!("{:02x}", x)).collect()
}

pub fn unhex(s: &str) -> Vec<u8> {
    if s == "-" {
        return Vec::new();
    }
    (0..s.len() / 2).map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap()).collect()
}

pub fn h64(s: &str) -> u64 {
    u64::from_str_radix(s, 16).unwrap()
}

pub fn gp(g: &GeoPoint) -> String {
    format!("{}:{}", dbits(g.longitude.native_value()), dbits(g.latitude.native_value()))
}

pub fn mkgp(lat_deg: f64, lon_deg: f64) -> GeoPoint {
    GeoPoint::new(Angle::degrees(lon_deg), Angle::degrees(lat_deg))
}

/// atoi() wie im C++-Treiber (nur Ganzzahlen im int-Bereich werden erzeugt).
pub fn atoi(s: &str) -> i32 {
    s.parse().unwrap()
}
