// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! Renderer/AirspacePreviewRenderer.cpp: nur `PrepareFill`, `UnprepareFill`, `PrepareOutline` (OpenGL-Zweig, Android).
//! Draw/GetPolygonPoints/DrawShape (Vorschaubild) werden vom Vertikalschnitt nicht benutzt.

use canvas_core::gl::{GL_BLEND, GL_ONE_MINUS_SRC_ALPHA, GL_SRC_ALPHA};
use canvas_core::{Brush, Canvas, GlApi};
use engine_airspace::class::AirspaceClass;

use crate::look::AirspaceLook;
use crate::settings::{AirspaceRendererSettings, ClassFillMode};

/// `AirspacePreviewRenderer::PrepareFill`
pub fn prepare_fill<C: Canvas, G: GlApi>(
    canvas: &mut C,
    gl: &G,
    class: AirspaceClass,
    look: &AirspaceLook,
    settings: &AirspaceRendererSettings,
) -> bool {
    let class_settings = &settings.classes[class as usize];
    let class_look = &look.classes[class as usize];
    if class_settings.fill_mode == ClassFillMode::None {
        return false;
    }
    gl.enable(GL_BLEND);
    gl.blend_func(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA);
    canvas.select_brush(Brush::new(class_look.fill_color.with_alpha(48)));
    canvas.select_null_pen();
    true
}

/// `AirspacePreviewRenderer::UnprepareFill`
pub fn unprepare_fill<G: GlApi>(gl: &G) {
    gl.disable(GL_BLEND);
}

/// `AirspacePreviewRenderer::PrepareOutline`
pub fn prepare_outline<C: Canvas>(
    canvas: &mut C,
    class: AirspaceClass,
    look: &AirspaceLook,
    settings: &AirspaceRendererSettings,
) -> bool {
    if settings.black_outline {
        canvas.select_black_pen();
    } else {
        if settings.classes[class as usize].border_width == 0 {
            return false;
        }
        // border_pen ist genau dann gesetzt, wenn border_width != 0 (look.rs)
        let pen = look.classes[class as usize].border_pen.expect("border_pen bei border_width != 0");
        canvas.select_pen(pen);
    }
    canvas.select_hollow_brush();
    true
}
