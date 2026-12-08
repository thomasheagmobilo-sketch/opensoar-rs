// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// util/Serial.hpp

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Serial {
    value: u32,
}

impl Serial {
    /// Nur Pruefhilfe (Differenztest k11): der Zaehlerstand.
    pub const fn value(&self) -> u32 {
        self.value
    }

    pub fn increment(&mut self) {
        self.value = self.value.wrapping_add(1);
    }
}
