// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
#![allow(clippy::manual_clamp, clippy::needless_range_loop, clippy::needless_late_init)] // Struktur des C++-Originals bewusst beibehalten
//! Renderer/VarioBarRenderer.cpp (OpenGL-Zweig) und Look/VarioBarLook.cpp. `BulkPixelPoint` ist 16 Bit;
//! `int16 += int` rechnet in `int` und schneidet danach auf 16 Bit ab.

use canvas_core::{Brush, Canvas, Color, Font, GlApi, Pen, ScopeAlphaBlend, dark_color, light_color};
use einheiten::user_units::format_user_vertical_speed;
use projection_core::dim::{BulkPixelPoint, PixelPoint, PixelRect};
use projection_core::layout::Layout;

use crate::text_in_box::{Alignment, LabelShape, TextInBoxMode, text_in_box};
use crate::wind_arrow_look::ALPHA_OVERLAY;

/// `VarioBarLook`
pub struct VarioBarLook {
    pub pen_climb: Pen,
    pub brush_climb: Brush,
    pub brush_climb_avg: Brush,
    pub pen_sink: Pen,
    pub brush_sink: Brush,
    pub brush_sink_avg: Brush,
    pub pen_mc: Pen,
    pub brush_mc: Brush,
    pub font: Font,
}

impl VarioBarLook {
    pub fn initialise(layout: &Layout, font: Font) -> Self {
        let alpha = ALPHA_OVERLAY;
        let red = Color::rgb(0xff, 0x00, 0x00);
        let green = Color::rgb(0x00, 0xff, 0x00);
        let gray = Color::rgb(0x80, 0x80, 0x80);
        Self {
            brush_sink: Brush::new(red.with_alpha(alpha)),
            brush_sink_avg: Brush::new(light_color(red).with_alpha(alpha)),
            pen_sink: Pen::solid(layout.scale_pen_width(1), dark_color(red)),
            brush_climb: Brush::new(green.with_alpha(alpha)),
            brush_climb_avg: Brush::new(light_color(light_color(green)).with_alpha(alpha)),
            pen_climb: Pen::solid(layout.scale_pen_width(1), dark_color(green)),
            brush_mc: Brush::new(gray.with_alpha(alpha)),
            pen_mc: Pen::solid(layout.scale_pen_width(1), dark_color(gray)),
            font,
        }
    }
}

/// Die Felder von `MoreData`/`DerivedInfo`/`GlidePolar`, die der Renderer liest.
#[derive(Clone, Copy, Debug)]
pub struct VarioBarInfo {
    /// `basic.brutto_vario`
    pub brutto_vario: f64,
    /// `calculated.average`
    pub average: f64,
    /// `glide_polar.GetMC()`
    pub mc: f64,
}

pub struct VarioBarRenderer<'a> {
    pub look: &'a VarioBarLook,
}

fn set(v: &mut i16, value: i32) {
    *v = value as i16;
}

fn upd(v: &mut i16, f: impl FnOnce(i32) -> i32) {
    *v = f(*v as i32) as i16;
}

impl VarioBarRenderer<'_> {
    pub fn draw<C: Canvas, G: GlApi>(
        &self,
        canvas: &mut C,
        gl: &G,
        layout: &Layout,
        rc: &PixelRect,
        info: &VarioBarInfo,
        vario_bar_avg_enabled: bool,
    ) {
        let look = self.look;
        let _alpha_blend = ScopeAlphaBlend::new(gl);

        let mut vario_bar = [(0, 0), (9, -9), (18, 0), (18, 0), (9, 0), (0, 0)].map(|(x, y)| BulkPixelPoint::new(x, y));
        let mut vario_bar_avg = [(0, 0), (9, -9), (9, 0), (0, 0)].map(|(x, y)| BulkPixelPoint::new(x, y));
        let mut clipping_arrow =
            [(0, 0), (9, 9), (18, 0), (18, 6), (9, 15), (0, 6)].map(|(x, y)| BulkPixelPoint::new(x, y));
        let mut clipping_arrow_av = [(0, 0), (9, 9), (9, 15), (0, 6)].map(|(x, y)| BulkPixelPoint::new(x, y));
        let mut mc_arrow =
            [(0, 0), (9, -9), (18, 0), (18, -2), (9, -11), (0, -2)].map(|(x, y)| BulkPixelPoint::new(x, y));

        let y0 = rc.bottom.wrapping_add(rc.top) / 2;

        // std::max(a, b) = (a < b) ? b : a (anders als f64::max bei NaN)
        let a = layout.scale_unsigned(70) as f64 / (rc.bottom.wrapping_sub(rc.top) as u32) as f64;
        let size_divisor = if a < 0.15 { 0.15 } else { a };

        let dy_variobar: i32;
        let dy_variobar_av: i32;
        let dy_variobar_mc: i32;

        let mut clipping_arrow_offset = layout.scale_int(4);
        let mut clipping_arrow_av_offset = layout.scale_int(4);

        let mut vario_gross = info.brutto_vario;

        let value = format_user_vertical_speed(vario_gross, false, true);
        let value = String::from_utf8_lossy(&value).into_owned();
        canvas.select_font(&look.font);
        let text_size = canvas.calc_text_size(&value);

        let mut vario_avg = info.average;

        // cut vario_gross at +- 5 meters/s
        if vario_gross > 5.0 {
            vario_gross = 5.0;
        }
        if vario_gross < -5.0 {
            vario_gross = -5.0;
        }

        let mut offset = (vario_gross / size_divisor) as i32;
        offset = layout.scale_int(offset);
        if vario_gross <= 0.0 {
            set(&mut vario_bar[1].y, layout.scale_int(9));
            dy_variobar = (text_size.height as i32).wrapping_add(2);
        } else {
            set(&mut vario_bar[1].y, -layout.scale_int(9));
            for i in [1usize, 3, 4, 5] {
                let y = -(clipping_arrow[i].y as i32);
                set(&mut clipping_arrow[i].y, y);
            }
            clipping_arrow_offset = -clipping_arrow_offset;
            dy_variobar = -1;
        }

        // cut vario_avg at +- 5 meters/s
        if vario_avg > 5.0 {
            vario_avg = 5.0;
        }
        if vario_avg < -5.0 {
            vario_avg = -5.0;
        }

        let mut offset_avg = (vario_avg / size_divisor) as i32;
        offset_avg = layout.scale_int(offset_avg);
        if vario_avg <= 0.0 {
            set(&mut vario_bar_avg[1].y, layout.scale_int(9));
            dy_variobar_av = (text_size.height as i32).wrapping_add(2);
        } else {
            set(&mut vario_bar_avg[1].y, -layout.scale_int(9));
            for i in [1usize, 2, 3] {
                let y = -(clipping_arrow_av[i].y as i32);
                set(&mut clipping_arrow_av[i].y, y);
            }
            clipping_arrow_av_offset = -clipping_arrow_av_offset;
            dy_variobar_av = -1;
        }

        // clip MC value
        let mut mc_val = info.mc;
        if mc_val > 5.0 {
            mc_val = 5.0;
        }
        if mc_val <= 0.0 {
            dy_variobar_mc = (text_size.height as i32).wrapping_add(2);
        } else {
            dy_variobar_mc = -1;
        }

        let mut offset_mc = (mc_val / size_divisor) as i32;
        offset_mc = layout.scale_int(offset_mc);

        for p in vario_bar.iter_mut() {
            upd(&mut p.y, |v| v.wrapping_add(y0.wrapping_add(dy_variobar)));
            upd(&mut p.x, |v| rc.right.wrapping_sub(layout.scale_int(v)));
        }
        for i in 0..3 {
            upd(&mut vario_bar[i].y, |v| v.wrapping_sub(offset));
        }

        for p in vario_bar_avg.iter_mut() {
            upd(&mut p.y, |v| v.wrapping_add(y0.wrapping_add(dy_variobar_av)));
            upd(&mut p.x, |v| rc.right.wrapping_sub(layout.scale_int(v)));
        }
        for i in 0..2 {
            upd(&mut vario_bar_avg[i].y, |v| v.wrapping_sub(offset_avg));
        }

        // prepare mc arrow
        for p in mc_arrow.iter_mut() {
            upd(&mut p.y, |v| {
                layout
                    .scale_int(v)
                    .wrapping_add(y0)
                    .wrapping_sub(offset_mc)
                    .wrapping_add(dy_variobar_mc)
            });
            upd(&mut p.x, |v| rc.right.wrapping_sub(layout.scale_int(v)));
        }

        // prepare clipping arrow
        for p in clipping_arrow.iter_mut() {
            upd(&mut p.y, |v| {
                layout
                    .scale_int(v)
                    .wrapping_add(y0)
                    .wrapping_sub(offset)
                    .wrapping_add(clipping_arrow_offset)
                    .wrapping_add(dy_variobar)
            });
            upd(&mut p.x, |v| rc.right.wrapping_sub(layout.scale_int(v)));
        }

        // prepare clipping avg
        for p in clipping_arrow_av.iter_mut() {
            upd(&mut p.y, |v| {
                layout
                    .scale_int(v)
                    .wrapping_add(y0)
                    .wrapping_sub(offset_avg)
                    .wrapping_add(clipping_arrow_av_offset)
                    .wrapping_add(dy_variobar_av)
            });
            upd(&mut p.x, |v| rc.right.wrapping_sub(layout.scale_int(v)));
        }

        // draw actual vario bar
        if vario_gross <= 0.0 {
            canvas.select_pen(look.pen_sink);
            canvas.select_brush(look.brush_sink);
        } else {
            canvas.select_pen(look.pen_climb);
            canvas.select_brush(look.brush_climb);
        }
        canvas.draw_polygon(&vario_bar);

        // draw clipping arrow
        if vario_gross <= -5.0 || vario_gross >= 5.0 {
            canvas.draw_polygon(&clipping_arrow);
        }

        // draw avg vario bar
        if vario_avg <= 0.0 && vario_bar_avg_enabled {
            canvas.select_pen(look.pen_sink);
            canvas.select_brush(look.brush_sink_avg);
        } else {
            canvas.select_pen(look.pen_climb);
            canvas.select_brush(look.brush_climb_avg);
        }
        canvas.draw_polygon(&vario_bar_avg);

        if vario_avg <= -5.0 || vario_avg >= 5.0 {
            canvas.draw_polygon(&clipping_arrow_av);
        }

        // draw MC arrow
        canvas.select_pen(look.pen_mc);
        canvas.select_brush(look.brush_mc);
        canvas.draw_polygon(&mc_arrow);

        // draw text
        canvas.set_text_color(Color::black());
        canvas.set_background_color(Color::white());

        let mut style = TextInBoxMode {
            shape: LabelShape::RoundedBlack,
            move_in_view: true,
            ..TextInBoxMode::default()
        };
        if text_size.width < layout.scale_unsigned(18) {
            style.align = Alignment::Right;
            text_in_box(canvas, gl, layout, &value, PixelPoint::new(rc.right, y0), style, rc, None);
        } else {
            text_in_box(
                canvas,
                gl,
                layout,
                &value,
                PixelPoint::new(rc.right.wrapping_sub(layout.scale_int(18)), y0),
                style,
                rc,
                None,
            );
        }
    }
}
