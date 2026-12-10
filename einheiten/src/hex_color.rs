// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Formatter/HexColor.cpp (RGB8Color als Tripel).
use crate::cfmt::{Arg, snprintf};

pub fn format_hex_color(size: usize, color: (u8, u8, u8)) -> Vec<u8> {
    assert!(size >= 7);
    snprintf("#%02X%02X%02X", &[Arg::u(color.0 as u64), Arg::u(color.1 as u64), Arg::u(color.2 as u64)], size)
}

/// `strtoul(p, &end, 16)` (glibc/bionic/Apple-gleich): liefert Wert und Länge des verbrauchten Textes.
pub fn strtoul16(p: &[u8]) -> (u64, usize) {
    let is_space = |c: u8| matches!(c, b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r');
    let mut i = 0;
    while i < p.len() && is_space(p[i]) {
        i += 1;
    }
    let mut neg = false;
    if i < p.len() && (p[i] == b'+' || p[i] == b'-') {
        neg = p[i] == b'-';
        i += 1;
    }
    // "0x" nur, wenn danach eine Hexziffer folgt
    if i + 2 < p.len() && p[i] == b'0' && (p[i + 1] == b'x' || p[i + 1] == b'X') && p[i + 2].is_ascii_hexdigit() {
        i += 2;
    }
    let start = i;
    let mut v: u64 = 0;
    let mut overflow = false;
    while i < p.len() && p[i].is_ascii_hexdigit() {
        let d = (p[i] as char).to_digit(16).unwrap() as u64;
        match v.checked_mul(16).and_then(|x| x.checked_add(d)) {
            Some(n) => v = n,
            None => overflow = true,
        }
        i += 1;
    }
    if i == start {
        return (0, 0);
    }
    if overflow {
        return (u64::MAX, i);
    }
    (if neg { v.wrapping_neg() } else { v }, i)
}

/// ParseHexColor(buffer, color): `buffer` bis zum NUL.
pub fn parse_hex_color(buffer: &[u8]) -> Option<(u8, u8, u8)> {
    if buffer.first() != Some(&b'#') {
        return None;
    }
    let rest = &buffer[1..];
    let (v, used) = strtoul16(rest);
    if used != 6 {
        return None;
    }
    let value = v as u32; // (unsigned)strtoul
    Some(((value >> 16) as u8, (value >> 8) as u8, value as u8))
}
