// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! Renderer/CompassRenderer.cpp (OpenGL-Zweig) und der Kompass-Teil von Look/MapLook.cpp (Zeilen 15, 35-42;
//! HasColors() = true, IsDithered() = false, ColorWithAlpha = WithAlpha). `BulkPixelPoint` ist 16 Bit.

use canvas_core::{Brush, Canvas, Color, GlApi, Pen, ScopeAlphaBlend};
use math_core::Angle;
use math_core::fast_rotation::IntPoint2D;
use math_core::screen::polygon_rotate_shift;
use projection_core::dim::{BulkPixelPoint, PixelPoint, PixelRect};
use projection_core::layout::Layout;

use crate::wind_arrow_look::ALPHA_OVERLAY;

/// Kompass-Stifte und -Pinsel aus `MapLook`.
pub struct CompassLook {
    pub compass_brush: Brush,
    pub compass_pen: Pen,
    pub compass_triangle_brush: Brush,
    pub compass_triangle_pen: Pen,
}

impl CompassLook {
    pub fn initialise(layout: &Layout) -> Self {
        let alpha = ALPHA_OVERLAY;
        Self {
            compass_brush: Brush::new(Color::rgb(207, 207, 207).with_alpha(alpha)),
            compass_pen: Pen::solid(layout.scale_pen_width(1), Color::gray()),
            compass_triangle_brush: Brush::new(Color::rgb(50, 50, 50).with_alpha(alpha)),
            compass_triangle_pen: Pen::solid(layout.scale_pen_width(1), Color::gray()),
        }
    }
}

pub struct CompassRenderer<'a> {
    look: &'a CompassLook,
}

fn rotated(base: &[(i32, i32)], pos: PixelPoint, angle: Angle, scale: i32) -> Vec<BulkPixelPoint> {
    let mut ip: Vec<IntPoint2D> = base.iter().map(|&(x, y)| IntPoint2D::new(x, y)).collect();
    polygon_rotate_shift(&mut ip, IntPoint2D::new(pos.x, pos.y), angle, scale);
    ip.iter().map(|s| BulkPixelPoint::new(s.x, s.y)).collect()
}

impl<'a> CompassRenderer<'a> {
    pub fn new(look: &'a CompassLook) -> Self {
        Self { look }
    }

    /// `Draw(canvas, screen_angle, PixelRect rc)`
    pub fn draw_rect<C: Canvas, G: GlApi>(
        &self,
        canvas: &mut C,
        gl: &G,
        layout: &Layout,
        screen_angle: Angle,
        rc: &PixelRect,
    ) {
        let pos = PixelPoint::new(
            rc.right.wrapping_sub(layout.scale_int(19)),
            layout.scale_int(19).wrapping_add(rc.top),
        );
        self.draw(canvas, gl, layout, screen_angle, pos);
    }

    /// `Draw(canvas, screen_angle, PixelPoint pos)`
    pub fn draw<C: Canvas, G: GlApi>(
        &self,
        canvas: &mut C,
        gl: &G,
        layout: &Layout,
        screen_angle: Angle,
        pos: PixelPoint,
    ) {
        canvas.select_pen(self.look.compass_pen);
        canvas.select_brush(self.look.compass_brush);

        let _alpha_blend = ScopeAlphaBlend::new(gl);
        let scale = layout.scale_unsigned(100) as i32;

        // North arrow
        let arrow = rotated(&[(0, -13), (-6, 10), (0, 4), (6, 10)], pos, -screen_angle, scale);
        canvas.draw_polygon(&arrow);

        canvas.select_pen(self.look.compass_triangle_pen);
        canvas.select_brush(self.look.compass_triangle_brush);

        let black_triangle = rotated(&[(0, -13), (6, 10), (0, 4)], pos, -screen_angle, scale);
        canvas.draw_polygon(&black_triangle);
    }
}
