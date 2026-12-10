// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! Look/OverlayLook.cpp (OpenGL-Zweig) und Renderer/MapScaleRenderer.cpp.

use canvas_core::{Canvas, Color, Font, GlApi, Log, Pen};
use einheiten::user_units::format_user_map_scale;
use projection_core::dim::{PixelPoint, PixelRect};
use projection_core::layout::Layout;
use projection_core::window_projection::WindowProjection;

use crate::icon::{
    IDB_MAPSCALE_LEFT, IDB_MAPSCALE_LEFT_HD, IDB_MAPSCALE_LEFT_UHD, IDB_MAPSCALE_RIGHT, IDB_MAPSCALE_RIGHT_HD,
    IDB_MAPSCALE_RIGHT_UHD, MaskedIcon,
};

/// `struct OverlayLook`; `overlay_font` ist die fette Schrift (`bold_font`).
pub struct OverlayLook {
    pub map_scale_left_icon: MaskedIcon,
    pub map_scale_right_icon: MaskedIcon,
    pub overlay_font: Font,
    pub crosshair_pen: Pen,
    pub crosshair_pen_alias: Pen,
}

impl OverlayLook {
    /// `OverlayLook::Initialise(font, bold_font)`; `vdpi` ist `Layout::vdpi`.
    pub fn initialise(layout: &Layout, vdpi: u32, bold_font: Font) -> Self {
        let mut left = MaskedIcon::default();
        left.load_resource(layout, vdpi, IDB_MAPSCALE_LEFT, IDB_MAPSCALE_LEFT_HD, IDB_MAPSCALE_LEFT_UHD, false);
        let mut right = MaskedIcon::default();
        right.load_resource(layout, vdpi, IDB_MAPSCALE_RIGHT, IDB_MAPSCALE_RIGHT_HD, IDB_MAPSCALE_RIGHT_UHD, false);
        Self {
            map_scale_left_icon: left,
            map_scale_right_icon: right,
            overlay_font: bold_font,
            crosshair_pen: Pen::solid(layout.scale_pen_width(2), Color::rgb(0x40, 0x40, 0x40)), // COLOR_DARK_GRAY
            crosshair_pen_alias: Pen::solid(layout.scale_pen_width(2), Color::white()),
        }
    }
}

/// `RenderMapScale(canvas, projection, rc, look)`
pub fn render_map_scale<C: Canvas, G: GlApi>(
    canvas: &mut C,
    log: &Log,
    gl: &G,
    layout: &Layout,
    projection: &WindowProjection,
    rc: &PixelRect,
    look: &OverlayLook,
) {
    if !projection.is_valid() {
        return;
    }

    let map_width = projection.get_screen_width_meters();

    let font = &look.overlay_font;
    canvas.select_font(font);
    let (buf, _unit) = format_user_map_scale(map_width, true);
    let buffer = String::from_utf8_lossy(&buf).into_owned();
    let text_size = canvas.calc_text_size(&buffer);

    // check if window too small to bother drawing
    if text_size.width.wrapping_mul(3) > (rc.right.wrapping_sub(rc.left)) as u32 {
        return;
    }

    let text_padding_x = layout.get_text_padding() as i32;
    let height = font.capital_height().wrapping_add(layout.get_text_padding()) as i32;

    let mut x = rc.left;
    look.map_scale_left_icon.draw(log, gl, PixelPoint::new(x, rc.bottom.wrapping_sub(height)));

    x = x.wrapping_add(look.map_scale_left_icon.size().width as i32);
    let left = x;
    let top = rc.bottom.wrapping_sub(height);
    let width = (2i32.wrapping_mul(text_padding_x)).wrapping_add(text_size.width as i32);
    canvas.draw_filled_rectangle_color(
        PixelRect { left, top, right: left.wrapping_add(width), bottom: top.wrapping_add(height) },
        Color::white(),
    );

    canvas.set_background_transparent();
    canvas.set_text_color(Color::black());
    x = x.wrapping_add(text_padding_x);
    canvas.draw_text(
        PixelPoint::new(x, rc.bottom.wrapping_sub(font.ascent_height().wrapping_add(layout.scale_unsigned(1)) as i32)),
        &buffer,
    );

    x = x.wrapping_add(text_padding_x).wrapping_add(text_size.width as i32);
    look.map_scale_right_icon.draw(log, gl, PixelPoint::new(x, rc.bottom.wrapping_sub(height)));
}
