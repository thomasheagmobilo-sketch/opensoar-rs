// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! Screen/Layout.hpp: nur der Teil, den Projektion und Kartenzeichner brauchen (Layout::scale_1024, Layout::Scale,
//! Layout::ScalePenWidth, Layout::VptScale, Layout::GetTextPadding).
//! Im Original sind das globale Variablen (Vorgabe 1024, 1024, 1024, 2); hier ein Wert, der den
//! betroffenen Funktionen übergeben wird (kein veränderlicher globaler Zustand, kein unsafe).

/// Entspricht `Layout::scale_1024` (Festkomma, 10 Nachkommabits).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
    pub scale_1024: u32,
    /// `Layout::pen_width_scale`
    pub pen_width_scale: u32,
    /// `Layout::vpt_scale`
    pub vpt_scale: u32,
    /// `Layout::text_padding`
    pub text_padding: u32,
}

impl Default for Layout {
    fn default() -> Self {
        Self { scale_1024: 1024, pen_width_scale: 1024, vpt_scale: 1024, text_padding: 2 }
    }
}

impl Layout {
    pub const fn new(scale_1024: u32) -> Self {
        Self { scale_1024, pen_width_scale: 1024, vpt_scale: 1024, text_padding: 2 }
    }

    /// Alle vier Werte setzen (Kartenzeichner).
    pub const fn with_all(scale_1024: u32, pen_width_scale: u32, vpt_scale: u32, text_padding: u32) -> Self {
        Self { scale_1024, pen_width_scale, vpt_scale, text_padding }
    }

    /// `Layout::ScalePenWidth(unsigned)`: `(width * pen_width_scale) >> 10`
    pub const fn scale_pen_width(&self, width: u32) -> u32 {
        width.wrapping_mul(self.pen_width_scale) >> 10
    }

    /// `Layout::VptScale(unsigned)`: `(pt * vpt_scale) >> 10`
    pub const fn vpt_scale(&self, pt: u32) -> u32 {
        pt.wrapping_mul(self.vpt_scale) >> 10
    }

    /// `Layout::GetTextPadding()`
    pub const fn get_text_padding(&self) -> u32 {
        self.text_padding
    }

    /// `Layout::Scale(unsigned)`: `(x * scale_1024) >> 10` in vorzeichenloser 32-Bit-Arithmetik.
    pub const fn scale_unsigned(&self, x: u32) -> u32 {
        x.wrapping_mul(self.scale_1024) >> 10
    }

    /// `Layout::Scale(int)`: `(x * int(scale_1024)) >> 10` (arithmetisches Schieben).
    pub const fn scale_int(&self, x: i32) -> i32 {
        x.wrapping_mul(self.scale_1024 as i32) >> 10
    }

    /// `Layout::Scale(double)`: `x * (scale_1024 / 1024.)`.
    pub fn scale_double(&self, x: f64) -> f64 {
        x * (self.scale_1024 as f64 / 1024.)
    }
}
