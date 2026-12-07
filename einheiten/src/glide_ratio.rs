// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Formatter/GlideRatioFormatter.cpp
use crate::cfmt::{Arg, snprintf};

pub fn format_glide_ratio(size: usize, gr: f64) -> Vec<u8> {
    assert!(size >= 8);
    snprintf(if gr.abs() < 100. { "%.1f" } else { "%.0f" }, &[Arg::f(gr)], size)
}
