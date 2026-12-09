// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RoughSpeed {
    pub value: u16,
}

/// Import(): `(uint16_t)(x * 512)` (RoughSpeed.hpp:19). Ausserhalb von 0..128 m/s ist das in C++ undefiniert;
/// arm64 (Android, Mac-Referenz) wandelt mit fcvtzs in int32 (saettigend, NaN = 0) und kuerzt auf 16 Bit.
/// Rust `as u16` saettigte dagegen auf 0..65535, darum der Umweg ueber i32.
fn import(x: f64) -> u16 {
    (x * 512.0) as i32 as u16
}

impl RoughSpeed {
    pub fn new(value: f64) -> Self {
        Self { value: import(value) }
    }

    pub const fn from_raw(value: u16) -> Self {
        Self { value }
    }

    pub fn set(&mut self, other: f64) {
        self.value = import(other);
    }

    pub const fn as_double(&self) -> f64 {
        self.value as f64 / 512.0
    }
}
