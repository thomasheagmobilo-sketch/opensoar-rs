// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! Screen/Layout.hpp: nur der Teil, den die Projektion braucht (Layout::scale_1024 und Layout::Scale).
//! Im Original ist `scale_1024` eine globale Variable (Vorgabe 1024); hier ein Wert, der den
//! betroffenen Funktionen übergeben wird (kein veränderlicher globaler Zustand, kein unsafe).

/// Entspricht `Layout::scale_1024` (Festkomma, 10 Nachkommabits).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
    pub scale_1024: u32,
}

impl Default for Layout {
    fn default() -> Self {
        Self { scale_1024: 1024 }
    }
}

impl Layout {
    pub const fn new(scale_1024: u32) -> Self {
        Self { scale_1024 }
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
