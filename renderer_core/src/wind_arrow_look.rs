// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! Look/WindArrowLook.cpp (HasColors() = true, IsDithered() = false, ColorWithAlpha = WithAlpha).

use canvas_core::{Brush, Color, Font, Pen, PenStyle, dark_color, light_color};
use projection_core::layout::Layout;

pub const ALPHA_OVERLAY: u8 = 0xA0;

pub struct WindArrowLook {
    pub arrow_pen: Pen,
    pub shaft_pen: Pen,
    pub arrow_brush: Brush,
    pub arrow_brush_extern: Brush,
    pub arrow_brush_instantaneous: Brush,
    pub font: Font,
}

impl WindArrowLook {
    pub fn initialise(font: &Font, inverse: bool, layout: &Layout) -> Self {
        let gray = Color::gray();
        let arrow_pen = Pen::solid(
            layout.scale_pen_width(1),
            if inverse { light_color(gray) } else { dark_color(gray) },
        );
        let shaft_pen = Pen::new(
            PenStyle::Dash2,
            layout.scale_pen_width(1),
            if inverse { Color::white() } else { Color::black() },
        );
        let arrow_brush = Brush::new(gray.with_alpha(ALPHA_OVERLAY));
        let color_extern = Color::rgb(0x80, 0x80, 0xff); // a light blue
        let arrow_brush_extern = Brush::new(color_extern.with_alpha(ALPHA_OVERLAY));
        let color_instantaneous = Color::rgb(0x80, 0xff, 0x80); // a light green
        let arrow_brush_instantaneous = Brush::new(color_instantaneous.with_alpha(ALPHA_OVERLAY));

        Self {
            arrow_pen,
            shaft_pen,
            arrow_brush,
            arrow_brush_extern,
            arrow_brush_instantaneous,
            font: *font,
        }
    }
}
