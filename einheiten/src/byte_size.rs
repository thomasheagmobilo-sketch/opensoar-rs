// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Formatter/ByteSizeFormatter.cpp
use crate::cfmt::{Arg, snprintf};

pub fn format_byte_size(size: usize, bytes: u64, simple: bool) -> Vec<u8> {
    assert!(size >= 8);
    const UNITS: [&str; 4] = ["B", "KB", "MB", "GB"];
    const SIMPLE_UNITS: [&str; 4] = ["B", "K", "M", "G"];

    let mut value = bytes as f64;
    let mut i = 0usize;
    while value >= 1024. && i < UNITS.len() - 1 {
        i += 1;
        value /= 1024.;
    }

    let unit = if simple { SIMPLE_UNITS[i] } else { UNITS[i] };
    let format = if value >= 100. || i == 0 {
        if simple { "%.0f%s" } else { "%.0f %s" }
    } else if value >= 10. {
        if simple { "%.1f%s" } else { "%.1f %s" }
    } else if simple {
        "%.1f%s"
    } else {
        "%.2f %s"
    };
    snprintf(format, &[Arg::f(value), Arg::s(unit.as_bytes())], size)
}
