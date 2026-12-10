// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
#![allow(clippy::manual_clamp, clippy::needless_range_loop)] // Struktur des C++-Originals bewusst beibehalten
//! Renderer/FinalGlideBarRenderer.cpp (OpenGL-Zweig) und Look/FinalGlideBarLook.cpp
//! (`HasColors()` = true, `ColorWithAlpha` = `WithAlpha`). `BulkPixelPoint` ist 16 Bit; `int16 += int` rechnet
//! in `int` und schneidet danach auf 16 Bit ab.

use canvas_core::{Brush, Canvas, Color, Font, GlApi, Pen, ScopeAlphaBlend, dark_color, light_color};
use einheiten::user_units::format_user_altitude;
use projection_core::dim::{BulkPixelPoint, PixelPoint, PixelRect};
use projection_core::layout::Layout;

use crate::task_look::TaskLook;
use crate::text_in_box::{Alignment, LabelShape, TextInBoxMode, text_in_box};
use crate::wind_arrow_look::ALPHA_OVERLAY;

/// `FinalGlideBarLook`
pub struct FinalGlideBarLook {
    pub pen_above: Pen,
    pub brush_above: Brush,
    pub brush_above_mc0: Brush,
    pub pen_below: Pen,
    pub brush_below: Brush,
    pub brush_below_mc0: Brush,
    pub pen_below_landable: Pen,
    pub brush_below_landable: Brush,
    pub brush_below_landable_mc0: Brush,
    pub font: Font,
}

impl FinalGlideBarLook {
    pub fn initialise(layout: &Layout, font: Font) -> Self {
        let alpha = ALPHA_OVERLAY;
        let red = Color::rgb(0xff, 0x00, 0x00);
        let orange = Color::rgb(0xff, 0xa2, 0x00);
        let green = Color::rgb(0x00, 0xff, 0x00);
        Self {
            brush_below: Brush::new(red.with_alpha(ALPHA_OVERLAY)),
            brush_below_mc0: Brush::new(light_color(red).with_alpha(alpha)),
            pen_below: Pen::solid(layout.scale_pen_width(1), dark_color(red)),
            brush_below_landable: Brush::new(orange.with_alpha(alpha)),
            brush_below_landable_mc0: Brush::new(light_color(orange).with_alpha(alpha)),
            pen_below_landable: Pen::solid(layout.scale_pen_width(1), dark_color(orange)),
            brush_above: Brush::new(green.with_alpha(alpha)),
            brush_above_mc0: Brush::new(light_color(light_color(green)).with_alpha(alpha)),
            pen_above: Pen::solid(layout.scale_pen_width(1), dark_color(green)),
            font,
        }
    }
}

/// `GlideResult::Validity`: OK = 0, WIND_EXCESSIVE = 1, MACCREADY_INSUFFICIENT = 2, NO_SOLUTION = 3.
pub const VALIDITY_OK: u32 = 0;
pub const VALIDITY_NO_SOLUTION: u32 = 3;

/// Die Felder von `GlideResult`, die der Renderer liest.
#[derive(Clone, Copy, Debug)]
pub struct FinalGlideSolution {
    pub validity: u32,
    pub altitude_difference: f64,
    pub pure_glide_altitude_difference: f64,
}

impl FinalGlideSolution {
    fn is_ok(&self) -> bool {
        self.validity == VALIDITY_OK
    }

    fn is_defined(&self) -> bool {
        self.validity != VALIDITY_NO_SOLUTION
    }

    /// `SelectAltitudeDifference(GlideSettings)`
    fn select_altitude_difference(&self, predict_wind_drift: bool) -> f64 {
        if predict_wind_drift {
            self.altitude_difference
        } else {
            self.pure_glide_altitude_difference
        }
    }
}

/// Die Felder von `DerivedInfo`, die der Renderer liest.
#[derive(Clone, Copy, Debug)]
pub struct FinalGlideInfo {
    pub task_valid: bool,
    /// `task_stats.total.solution_remaining`
    pub solution: FinalGlideSolution,
    /// `task_stats.total.solution_mc0`
    pub solution_mc0: FinalGlideSolution,
    pub landable_reachable: bool,
    /// `terrain_warning_location.IsValid()`
    pub terrain_warning_valid: bool,
}

pub struct FinalGlideBarRenderer<'a> {
    pub look: &'a FinalGlideBarLook,
    pub task_look: &'a TaskLook,
}

fn set(v: &mut i16, value: i32) {
    *v = value as i16;
}

fn upd(v: &mut i16, f: impl FnOnce(i32) -> i32) {
    *v = f(*v as i32) as i16;
}

impl FinalGlideBarRenderer<'_> {
    #[allow(clippy::too_many_arguments)]
    pub fn draw<C: Canvas, G: GlApi>(
        &self,
        canvas: &mut C,
        gl: &G,
        layout: &Layout,
        rc: &PixelRect,
        calculated: &FinalGlideInfo,
        predict_wind_drift: bool,
        final_glide_bar_mc0_enabled: bool,
    ) {
        let look = self.look;
        let _alpha_blend = ScopeAlphaBlend::new(gl);

        let mut glide_bar = [(0, 0), (9, -9), (18, 0), (18, 0), (9, 0), (0, 0)]
            .map(|(x, y)| BulkPixelPoint::new(x, y));
        let mut glide_bar0 = [(0, 0), (9, -9), (9, 0), (0, 0)].map(|(x, y)| BulkPixelPoint::new(x, y));
        let mut clipping_arrow = [(0, 0), (9, 9), (18, 0), (18, 6), (9, 15), (0, 6)]
            .map(|(x, y)| BulkPixelPoint::new(x, y));
        let mut clipping_arrow0 = [(0, 0), (9, 9), (9, 15), (0, 6)].map(|(x, y)| BulkPixelPoint::new(x, y));

        let solution = &calculated.solution;
        let solution_mc0 = &calculated.solution_mc0;

        if !calculated.task_valid || !solution.is_ok() || !solution_mc0.is_defined() {
            return;
        }

        let y0 = rc.bottom.wrapping_add(rc.top) / 2;

        let height = rc.bottom.wrapping_sub(rc.top) as u32;
        let size_divisor = layout.scale_unsigned(3000u32 / height).max(4) as i32;

        let mut dy_glidebar: i32;
        let dy_glidebar0: i32;

        let value = format_user_altitude(solution.select_altitude_difference(predict_wind_drift), false);
        let value = String::from_utf8_lossy(&value).into_owned();

        canvas.select_font(&look.font);
        let text_size = canvas.calc_text_size(&value);

        let mut clipping_arrow_offset = layout.scale_int(4);
        let mut clipping_arrow0_offset = layout.scale_int(4);

        let mut altitude_difference = solution.select_altitude_difference(predict_wind_drift) as i32;
        let mut altitude_difference0 = solution_mc0.select_altitude_difference(predict_wind_drift) as i32;

        if altitude_difference > 468 {
            altitude_difference = 468;
        }
        if altitude_difference < -468 {
            altitude_difference = -468;
        }

        let mut offset = altitude_difference / size_divisor;
        offset = layout.scale_int(offset);

        if altitude_difference <= 0 {
            set(&mut glide_bar[1].y, layout.scale_int(9));
            dy_glidebar = (text_size.height as i32).wrapping_add(2);
        } else {
            set(&mut glide_bar[1].y, -layout.scale_int(9));
            for i in [1usize, 3, 4, 5] {
                let y = -(clipping_arrow[i].y as i32);
                set(&mut clipping_arrow[i].y, y);
            }
            clipping_arrow_offset = -clipping_arrow_offset;
            dy_glidebar = -1;
        }

        if altitude_difference0 > 468 {
            altitude_difference0 = 468;
        }
        if altitude_difference0 < -468 {
            altitude_difference0 = -468;
        }

        let mut offset0 = altitude_difference0 / size_divisor;
        offset0 = layout.scale_int(offset0);

        if altitude_difference0 <= 0 {
            set(&mut glide_bar0[1].y, layout.scale_int(9));
            dy_glidebar0 = (text_size.height as i32).wrapping_add(2);
        } else {
            set(&mut glide_bar0[1].y, -layout.scale_int(9));
            for i in [1usize, 2, 3] {
                let y = -(clipping_arrow0[i].y as i32);
                set(&mut clipping_arrow0[i].y, y);
            }
            clipping_arrow0_offset = -clipping_arrow0_offset;
            dy_glidebar0 = -1;
        }
        let _ = &mut dy_glidebar;

        for p in glide_bar.iter_mut() {
            upd(&mut p.y, |v| v.wrapping_add(y0.wrapping_add(dy_glidebar)));
            upd(&mut p.x, |v| layout.scale_int(v).wrapping_add(rc.left));
        }
        for i in 0..3 {
            upd(&mut glide_bar[i].y, |v| v.wrapping_sub(offset));
        }

        for p in glide_bar0.iter_mut() {
            upd(&mut p.y, |v| v.wrapping_add(y0.wrapping_add(dy_glidebar0)));
            upd(&mut p.x, |v| layout.scale_int(v).wrapping_add(rc.left));
        }
        for i in 0..2 {
            upd(&mut glide_bar0[i].y, |v| v.wrapping_sub(offset0));
        }

        if altitude_difference0 >= altitude_difference && altitude_difference > 0 {
            // both above and mc0 arrow larger than mc arrow
            glide_bar0[2].y = glide_bar[1].y;
            glide_bar0[3].y = glide_bar[0].y;
        }

        // prepare clipping arrow
        for p in clipping_arrow.iter_mut() {
            let y = layout
                .scale_int(p.y as i32)
                .wrapping_add(y0)
                .wrapping_sub(offset)
                .wrapping_add(clipping_arrow_offset)
                .wrapping_add(dy_glidebar);
            set(&mut p.y, y);
            upd(&mut p.x, |v| layout.scale_int(v).wrapping_add(rc.left));
        }

        // prepare clipping arrow mc0
        for p in clipping_arrow0.iter_mut() {
            let y = layout
                .scale_int(p.y as i32)
                .wrapping_add(y0)
                .wrapping_sub(offset0)
                .wrapping_add(clipping_arrow0_offset)
                .wrapping_add(dy_glidebar0);
            set(&mut p.y, y);
            upd(&mut p.x, |v| layout.scale_int(v).wrapping_add(rc.left));
        }

        // draw actual glide bar
        if altitude_difference <= 0 {
            if calculated.landable_reachable {
                canvas.select_pen(look.pen_below_landable);
                canvas.select_brush(look.brush_below_landable);
            } else {
                canvas.select_pen(look.pen_below);
                canvas.select_brush(look.brush_below);
            }
        } else {
            canvas.select_pen(look.pen_above);
            canvas.select_brush(look.brush_above);
        }
        canvas.draw_polygon(&glide_bar);

        // draw clipping arrow
        if altitude_difference <= -468 || altitude_difference >= 468 {
            canvas.draw_polygon(&clipping_arrow);
        }

        // draw glide bar at mc 0
        if altitude_difference0 <= 0 && final_glide_bar_mc0_enabled {
            if calculated.landable_reachable {
                canvas.select_pen(look.pen_below_landable);
                canvas.select_brush(look.brush_below_landable_mc0);
            } else {
                canvas.select_pen(look.pen_below);
                canvas.select_brush(look.brush_below_mc0);
            }
        } else {
            canvas.select_pen(look.pen_above);
            canvas.select_brush(look.brush_above_mc0);
        }

        if (altitude_difference != altitude_difference0 || altitude_difference0 < 0) && final_glide_bar_mc0_enabled {
            canvas.draw_polygon(&glide_bar0);
            if altitude_difference0 <= -468 || altitude_difference0 >= 468 {
                canvas.draw_polygon(&clipping_arrow0);
            }
        }

        // draw cross (x) on final glide bar if unreachable at current Mc
        // or above final glide but impeded by obstacle
        let mut cross_sign: i32 = 0;
        if !solution.is_ok() {
            cross_sign = 1;
        }
        if calculated.terrain_warning_valid && altitude_difference > 0 {
            cross_sign = -1;
        }

        if cross_sign != 0 {
            let s4 = layout.scale_int(9 - 5);
            let s14 = layout.scale_int(9 + 5);
            canvas.select_pen(self.task_look.bearing_pen);
            canvas.draw_line(
                PixelPoint::new(s4, y0.wrapping_add(cross_sign.wrapping_mul(s4))),
                PixelPoint::new(s14, y0.wrapping_add(cross_sign.wrapping_mul(s14))),
            );
            canvas.draw_line(
                PixelPoint::new(s4, y0.wrapping_add(cross_sign.wrapping_mul(s14))),
                PixelPoint::new(s14, y0.wrapping_add(cross_sign.wrapping_mul(s4))),
            );
        }

        canvas.set_text_color(Color::black());
        canvas.set_background_color(Color::white());

        let mut style = TextInBoxMode {
            shape: LabelShape::RoundedBlack,
            move_in_view: true,
            ..TextInBoxMode::default()
        };
        if text_size.width < layout.scale_unsigned(18) {
            style.align = Alignment::Right;
            text_in_box(canvas, gl, layout, &value, PixelPoint::new(layout.scale_int(18), y0), style, rc, None);
        } else {
            text_in_box(canvas, gl, layout, &value, PixelPoint::new(0, y0), style, rc, None);
        }
    }
}
