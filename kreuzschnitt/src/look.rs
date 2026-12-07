// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! Look/ChartLook, Look/CrossSectionLook und der Teil von Look/AirspaceLook, den der Vertikalschnitt braucht
//! (classes[].fill_color/solid_brush/border_pen, name_font). Weggelassen: thick_pen, label_pen/-brush/-text_color,
//! intercept_icon, preset_colors, bitmaps/brushes (HAVE_HATCHED_BRUSH nicht definiert).

use canvas_core::{Brush, Color, Font, Pen, PenStyle};
use projection_core::layout::Layout;

use crate::settings::{AIRSPACE_CLASS_COUNT, AirspaceRendererSettings, Rgb8};

/// `Layout::FontScale(spt)`: `(spt * font_scale) >> 10`
pub const fn font_scale(font_scale: u32, spt: u32) -> u32 {
    spt.wrapping_mul(font_scale) >> 10
}

/// `Color(RGB8Color)`
pub fn color_of(c: Rgb8) -> Color {
    Color::rgb(c.r, c.g, c.b)
}

/// `ChartLook::Style` (Reihenfolge wie im Original)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChartStyle {
    BlueThinDash = 0,
    BlueDash,
    Blue,
    RedThickDash,
    Red,
    GreenDash,
    Green,
    Black,
    White,
    Grid,
    GridMinor,
    GridZero,
}

const STYLE_COUNT: usize = 12;

/// `ChartLook` (nur, was ChartRenderer Begin/Finish/Grid/Line/NoData liest; Pinsel und Farben der Balkendiagramme entfallen)
pub struct ChartLook {
    pens: [Pen; STYLE_COUNT],
    pub label_font: Font,
    pub axis_label_font: Font,
    pub axis_value_font: Font,
}

impl ChartLook {
    /// `ChartLook::Initialise()`; `font_scale_1024` ist `Layout::font_scale`
    pub fn new(layout: &Layout, font_scale_1024: u32) -> Self {
        let width_thin = layout.scale_pen_width(1);
        let width_normal = layout.scale_pen_width(2);
        let width_thick = layout.scale_pen_width(3);
        let blue = Color::rgb(0, 50, 255);
        let red = Color::rgb(200, 50, 50);
        let green = Color::rgb(0, 255, 0);
        let grid = Color::rgb(0xB0, 0xB0, 0xB0);
        let pens = [
            Pen::new(PenStyle::Dash2, width_thin, blue),
            Pen::new(PenStyle::Dash2, width_normal, blue),
            Pen::solid(width_normal, blue),
            Pen::new(PenStyle::Dash3, width_thick, red),
            Pen::solid(width_normal, red),
            Pen::new(PenStyle::Dash2, width_normal, green),
            Pen::solid(width_normal, green),
            Pen::solid(width_normal, Color::black()),
            Pen::solid(width_normal, Color::white()),
            Pen::new(PenStyle::Dash1, 1, grid),
            Pen::solid(1, grid),
            Pen::solid(width_normal, grid),
        ];
        Self {
            pens,
            label_font: Font::new(font_scale(font_scale_1024, 12), false, false),
            axis_label_font: Font::new(font_scale(font_scale_1024, 10), true, false),
            axis_value_font: Font::new(font_scale(font_scale_1024, 9), false, false),
        }
    }

    /// `GetPen(style)`
    pub fn get_pen(&self, style: ChartStyle) -> Pen {
        self.pens[style as usize]
    }
}

/// `CrossSectionLook` (ohne Verweis auf die Rasterschrift: die Schrift gehört dem Aufrufer)
pub struct CrossSectionLook {
    pub background_color: Color,
    pub text_color: Color,
    pub sky_color: Color,
    pub terrain_color: Color,
    pub terrain_brush: Brush,
    pub sea_color: Color,
    pub sea_brush: Brush,
    pub grid_pen: Pen,
    pub aircraft_brush: Brush,
    pub grid_font: Font,
}

impl CrossSectionLook {
    /// `CrossSectionLook::Initialise(grid_font)`
    pub fn new(grid_font: Font) -> Self {
        let text_color = Color::black();
        let terrain_color = Color::rgb(0x80, 0x45, 0x15);
        let sea_color = Color::rgb(0xbd, 0xc5, 0xd5);
        Self {
            background_color: Color::white(),
            text_color,
            sky_color: Color::rgb(0xa0, 0xd0, 0xf3),
            terrain_color,
            terrain_brush: Brush::new(terrain_color),
            sea_color,
            sea_brush: Brush::new(sea_color),
            grid_pen: Pen::new(PenStyle::Dash2, 1, Color::rgb(0x60, 0x60, 0x60)),
            aircraft_brush: Brush::new(text_color),
            grid_font,
        }
    }
}

/// `AirspaceClassLook`
#[derive(Clone, Copy, Debug)]
pub struct AirspaceClassLook {
    pub fill_color: Color,
    pub solid_brush: Brush,
    /// nur gesetzt, wenn `border_width != 0` (sonst nie gelesen: `PrepareOutline` gibt vorher auf)
    pub border_pen: Option<Pen>,
}

impl AirspaceClassLook {
    /// `AirspaceClassLook::Initialise(settings)`
    pub fn new(layout: &Layout, s: &crate::settings::AirspaceClassRendererSettings) -> Self {
        let fill_color = color_of(s.fill_color);
        let border_pen = if s.border_width != 0 {
            Some(Pen::solid(layout.scale_pen_width(s.border_width), color_of(s.border_color)))
        } else {
            None
        };
        Self { fill_color, solid_brush: Brush::new(fill_color), border_pen }
    }
}

/// `AirspaceLook`
pub struct AirspaceLook {
    pub classes: Vec<AirspaceClassLook>,
    pub name_font: Font,
}

impl AirspaceLook {
    /// `AirspaceLook::Initialise(settings, name_font)` (mit `Reinitialise`)
    pub fn new(layout: &Layout, settings: &AirspaceRendererSettings, name_font: Font) -> Self {
        let classes = (0..AIRSPACE_CLASS_COUNT).map(|i| AirspaceClassLook::new(layout, &settings.classes[i])).collect();
        Self { classes, name_font }
    }
}
