// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! Renderer/BestCruiseArrowRenderer.cpp (OpenGL-Zweig). `BulkPixelPoint` ist 16 Bit.

use canvas_core::{Canvas, GlApi, ScopeAlphaBlend};
use math_core::Angle;
use math_core::fast_rotation::IntPoint2D;
use math_core::screen::polygon_rotate_shift;
use projection_core::dim::{BulkPixelPoint, PixelPoint};
use projection_core::layout::Layout;

use crate::task_look::TaskLook;

/// Der von `Draw(..., DerivedInfo)` gelesene Ausschnitt.
#[derive(Clone, Copy, Debug)]
pub struct BestCruiseInfo {
    /// `calculated.turn_mode == CirclingMode::CLIMB`
    pub turn_mode_climb: bool,
    /// `calculated.task_stats.task_valid`
    pub task_valid: bool,
    /// `solution_remaining.IsOk()` (validity == OK)
    pub solution_ok: bool,
    /// `solution_remaining.vector.distance`
    pub distance: f64,
    /// `solution_remaining.cruise_track_bearing`
    pub cruise_track_bearing: Angle,
}

pub struct BestCruiseArrowRenderer;

impl BestCruiseArrowRenderer {
    pub fn draw<C: Canvas, G: GlApi>(
        canvas: &mut C,
        gl: &G,
        layout: &Layout,
        look: &TaskLook,
        screen_angle: Angle,
        best_cruise_angle: Angle,
        pos: PixelPoint,
    ) {
        canvas.select_pen(look.best_cruise_track_pen);
        canvas.select_brush(look.best_cruise_track_brush);

        let base: [(i32, i32); 7] = [(-1, -40), (-1, -62), (-6, -62), (0, -70), (6, -62), (1, -62), (1, -40)];
        let mut ip: Vec<IntPoint2D> = base.iter().map(|&(x, y)| IntPoint2D::new(x, y)).collect();
        polygon_rotate_shift(
            &mut ip,
            IntPoint2D::new(pos.x, pos.y),
            best_cruise_angle - screen_angle,
            layout.scale_unsigned(100) as i32,
        );
        let arrow: Vec<BulkPixelPoint> = ip.iter().map(|s| BulkPixelPoint::new(s.x, s.y)).collect();
        let _alpha_blend = ScopeAlphaBlend::new(gl);
        canvas.draw_polygon(&arrow);
    }

    pub fn draw_calculated<C: Canvas, G: GlApi>(
        canvas: &mut C,
        gl: &G,
        layout: &Layout,
        look: &TaskLook,
        screen_angle: Angle,
        pos: PixelPoint,
        calculated: &BestCruiseInfo,
    ) {
        if calculated.turn_mode_climb || !calculated.task_valid {
            return;
        }
        if !calculated.solution_ok || calculated.distance < 0.01 {
            return;
        }
        Self::draw(canvas, gl, layout, look, screen_angle, calculated.cruise_track_bearing, pos);
    }
}
