// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! Kleiner GL-Zustands-Recorder (enable/disable/blendfunc/blendcolor/scissor) und `ScopeAlphaBlend`
//! (ui/canvas/opengl/Scope.hpp).

use crate::log::{Log, emit, hex4, hex_f};

pub const GL_BLEND: u32 = 0x0BE2;
pub const GL_SRC_ALPHA: u32 = 0x0302;
pub const GL_ONE_MINUS_SRC_ALPHA: u32 = 0x0303;
pub const GL_CONSTANT_ALPHA: u32 = 0x8003;
pub const GL_ONE_MINUS_CONSTANT_ALPHA: u32 = 0x8004;
pub const GL_SCISSOR_TEST: u32 = 0x0C11;

pub trait GlApi {
    fn enable(&self, cap: u32);
    fn disable(&self, cap: u32);
    fn blend_func(&self, sfactor: u32, dfactor: u32);
    fn blend_color(&self, r: f32, g: f32, b: f32, a: f32);
    fn scissor(&self, x: i32, y: i32, width: i32, height: i32);
}

pub struct RecordingGl {
    log: Log,
}

impl RecordingGl {
    pub fn new(log: Log) -> Self {
        Self { log }
    }
}

impl GlApi for RecordingGl {
    fn enable(&self, cap: u32) {
        emit(&self.log, &format!("GL ENABLE {}", hex4(cap)));
    }

    fn disable(&self, cap: u32) {
        emit(&self.log, &format!("GL DISABLE {}", hex4(cap)));
    }

    fn blend_func(&self, sfactor: u32, dfactor: u32) {
        emit(&self.log, &format!("GL BLENDFUNC {} {}", hex4(sfactor), hex4(dfactor)));
    }

    fn blend_color(&self, r: f32, g: f32, b: f32, a: f32) {
        emit(
            &self.log,
            &format!("GL BLENDCOLOR {} {} {} {}", hex_f(r), hex_f(g), hex_f(b), hex_f(a)),
        );
    }

    fn scissor(&self, x: i32, y: i32, width: i32, height: i32) {
        emit(&self.log, &format!("GL SCISSOR {} {} {} {}", x, y, width, height));
    }
}

/// `ScopeAlphaBlend`: `glEnable(GL_BLEND)` + `glBlendFunc(SRC_ALPHA, ONE_MINUS_SRC_ALPHA)`, beim Verlassen `glDisable`.
pub struct ScopeAlphaBlend<'a, G: GlApi> {
    gl: &'a G,
}

impl<'a, G: GlApi> ScopeAlphaBlend<'a, G> {
    pub fn new(gl: &'a G) -> Self {
        gl.enable(GL_BLEND);
        gl.blend_func(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA);
        Self { gl }
    }
}

impl<G: GlApi> Drop for ScopeAlphaBlend<'_, G> {
    fn drop(&mut self) {
        self.gl.disable(GL_BLEND);
    }
}
