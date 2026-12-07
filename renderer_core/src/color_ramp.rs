// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! ui/canvas/Ramp.cpp (`ColorRampLookup`, `Interpolate`) und `ColorRamp`.

/// `RGB8Color` als (rot, grün, blau)
pub type Rgb8 = (u8, u8, u8);

/// `struct ColorRamp { short h; RGB8Color color; }`
#[derive(Clone, Copy, Debug)]
pub struct ColorRamp {
    pub h: i16,
    pub color: Rgb8,
}

fn interpolate_colors(c1: Rgb8, c2: Rgb8, f: u32, of: u32, interp_levels: u32) -> Rgb8 {
    let mix = |a: u8, b: u8| ((f.wrapping_mul(b as u32).wrapping_add(of.wrapping_mul(a as u32))) >> interp_levels) as u8;
    (mix(c1.0, c2.0), mix(c1.1, c2.1), mix(c1.2, c2.2))
}

fn interpolate(h: i32, c1: &ColorRamp, c2: &ColorRamp, interp_levels: u32) -> Rgb8 {
    if interp_levels == 0 {
        return c1.color;
    }
    let is: u32 = 1u32 << interp_levels;
    let f: u32 = ((h - c1.h as i32) as u32).wrapping_mul(is) / ((c2.h as i32 - c1.h as i32) as u32);
    let of = is.wrapping_sub(f);
    interpolate_colors(c1.color, c2.color, f, of, interp_levels)
}

/// `ColorRampLookup(h, ramp_colors, numramp, interp_levels)`
pub fn color_ramp_lookup(h: i32, ramp_colors: &[ColorRamp], interp_levels: u32) -> Rgb8 {
    let numramp = ramp_colors.len();
    let last = ramp_colors[numramp - 1];
    // Check if "h" is above the defined range
    if h >= last.h as i32 {
        return last.color;
    }
    // Iterate over color ramp control points and find the point above and below "h"
    let mut i = numramp - 1;
    while i > 0 {
        i -= 1;
        if h >= ramp_colors[i].h as i32 {
            return interpolate(h, &ramp_colors[i], &ramp_colors[i + 1], interp_levels);
        }
    }
    // "h" is below the defined range
    ramp_colors[0].color
}
