// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Formatter/AngleFormatter.cpp (Puffergröße `size` >= 8, sonst Assert wie im Original).
use crate::cfmt::{Arg, lround_c, snprintf};
use math_core::Angle;

pub fn format_bearing_degrees(size: usize, value_degrees: u32, suffix: Option<&[u8]>) -> Vec<u8> {
    assert!(size >= 8);
    match suffix {
        Some(s) => snprintf("%u\u{b0} %s", &[Arg::u(value_degrees as u64), Arg::s(s)], size),
        None => snprintf("%u\u{b0}", &[Arg::u(value_degrees as u64)], size),
    }
}

pub fn format_bearing(size: usize, value: Angle, suffix: Option<&[u8]>) -> Vec<u8> {
    format_bearing_degrees(size, lround_c(value.as_bearing().degrees_value()) as u32, suffix)
}

pub fn format_angle_delta(size: usize, value: Angle) -> Vec<u8> {
    assert!(size >= 8);
    let degrees = lround_c(value.as_delta().degrees_value());
    if degrees > 1 {
        snprintf("%u\u{b0}\u{bb}", &[Arg::u(degrees as u32 as u64)], size)
    } else if degrees < -1 {
        snprintf("\u{ab}%u\u{b0}", &[Arg::u((-degrees) as u32 as u64)], size)
    } else {
        "\u{ab} * \u{bb}".as_bytes().to_vec()
    }
}

pub fn format_vertical_angle_delta(size: usize, value: Angle) -> Vec<u8> {
    assert!(size >= 8);
    let degrees = lround_c(value.as_delta().degrees_value());
    if !(-1..=1).contains(&degrees) {
        snprintf("%+d\u{b0}", &[Arg::i(degrees as i32 as i64)], size)
    } else {
        b"--".to_vec()
    }
}
