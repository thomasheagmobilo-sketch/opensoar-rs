// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! Look/TrailLook.cpp und `TrailSettings` (MapSettings.hpp).

use canvas_core::{Brush, Color, Pen};
use projection_core::layout::Layout;

use crate::color_ramp::{ColorRamp, Rgb8, color_ramp_lookup};

/// `TrailSettings::Type`
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrailType {
    Vario1 = 0,
    Vario2 = 1,
    Altitude = 2,
    Vario1Dots = 3,
    Vario2Dots = 4,
    VarioDotsAndLines = 5,
    VarioEink = 6,
}

impl TrailType {
    pub fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::Vario1,
            1 => Self::Vario2,
            2 => Self::Altitude,
            3 => Self::Vario1Dots,
            4 => Self::Vario2Dots,
            5 => Self::VarioDotsAndLines,
            _ => Self::VarioEink,
        }
    }
}

/// `TrailSettings::Length`
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrailLength {
    Off = 0,
    Long = 1,
    Short = 2,
    Full = 3,
}

impl TrailLength {
    pub fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::Off,
            1 => Self::Long,
            2 => Self::Short,
            _ => Self::Full,
        }
    }
}

/// `TrailSettings` (die gelesenen Felder)
#[derive(Clone, Copy, Debug)]
pub struct TrailSettings {
    pub wind_drift_enabled: bool,
    pub scaling_enabled: bool,
    pub type_: TrailType,
    pub length: TrailLength,
}

pub const NUMSNAILCOLORS: usize = 15;

const fn cr(h: i16, r: u8, g: u8, b: u8) -> ColorRamp {
    ColorRamp { h, color: (r, g, b) }
}

const SNAIL_COLORS_VARIO: [ColorRamp; 3] = [cr(0, 0xc4, 0x80, 0x1e), cr(100, 0xa0, 0xa0, 0xa0), cr(200, 0x1e, 0xf1, 0x73)];
const SNAIL_COLORS_VARIO2: [ColorRamp; 4] =
    [cr(0, 0x00, 0x00, 0xff), cr(99, 0x00, 0xff, 0xff), cr(100, 0xff, 0xff, 0x00), cr(200, 0xff, 0x00, 0x00)];
const SNAIL_COLORS_VARIO_EINK: [ColorRamp; 2] = [cr(0, 0x00, 0x00, 0x00), cr(200, 0x80, 0x80, 0x80)];
const SNAIL_COLORS_ALT: [ColorRamp; 5] = [
    cr(0, 0xff, 0x00, 0x00),
    cr(50, 0xff, 0xff, 0x00),
    cr(100, 0x00, 0xff, 0x00),
    cr(150, 0x00, 0xff, 0xff),
    cr(200, 0x00, 0x00, 0xff),
];

/// `GetPortableColor` (Zuordnung Typ -> Farbtabelle)
pub fn get_portable_color(type_: TrailType, ramp_h: i16) -> Rgb8 {
    let h = ramp_h as i32;
    match type_ {
        TrailType::Altitude => color_ramp_lookup(h, &SNAIL_COLORS_ALT, 6),
        TrailType::Vario2 | TrailType::Vario2Dots | TrailType::VarioDotsAndLines => {
            color_ramp_lookup(h, &SNAIL_COLORS_VARIO2, 6)
        }
        TrailType::VarioEink => color_ramp_lookup(h, &SNAIL_COLORS_VARIO_EINK, 6),
        _ => color_ramp_lookup(h, &SNAIL_COLORS_VARIO, 6),
    }
}

pub struct TrailLook {
    pub trail_widths: [u32; NUMSNAILCOLORS],
    pub trail_brushes: [Brush; NUMSNAILCOLORS],
    pub trail_pens: [Pen; NUMSNAILCOLORS],
    pub scaled_trail_pens: [Pen; NUMSNAILCOLORS],
    pub trace_pen: Pen,
}

impl TrailLook {
    /// `TrailLook::Initialise(settings)`
    pub fn initialise(settings: &TrailSettings, layout: &Layout) -> Self {
        let minwidth = layout.scale_pen_width(2);
        let black = Color::black();
        let mut look = Self {
            trail_widths: [0; NUMSNAILCOLORS],
            trail_brushes: [Brush::new(black); NUMSNAILCOLORS],
            trail_pens: [Pen::solid(0, black); NUMSNAILCOLORS],
            scaled_trail_pens: [Pen::solid(0, black); NUMSNAILCOLORS],
            trace_pen: Pen::solid(minwidth, Color::rgb(50, 243, 45)),
        };
        for i in 0..NUMSNAILCOLORS {
            let ih = (i * 200 / (NUMSNAILCOLORS - 1)) as i16;
            let (r, g, b) = get_portable_color(settings.type_, ih);
            let color = Color::rgb(r, g, b);
            let iwidth = if i < NUMSNAILCOLORS / 2 || !settings.scaling_enabled {
                minwidth
            } else {
                minwidth.max(
                    ((i - NUMSNAILCOLORS / 2) as u32).wrapping_mul(layout.scale_pen_width(16)) / NUMSNAILCOLORS as u32,
                )
            };
            look.trail_widths[i] = iwidth;
            look.trail_brushes[i] = Brush::new(color);
            look.trail_pens[i] = Pen::solid(minwidth, color);
            look.scaled_trail_pens[i] = Pen::solid(iwidth, color);
        }
        look
    }
}
