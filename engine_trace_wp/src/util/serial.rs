// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Übersetzung von util/Serial.hpp

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Serial {
    value: u32,
}

impl Serial {
    pub const fn new() -> Self {
        Self { value: 0 }
    }

    /// Lesezugriff auf den Zählerwert (im Original private `value`, vom Treiber lesbar)
    pub const fn get(&self) -> u32 {
        self.value
    }

    /// operator++
    pub fn increment(&mut self) -> &mut Self {
        self.value = self.value.wrapping_add(1);
        self
    }
}
