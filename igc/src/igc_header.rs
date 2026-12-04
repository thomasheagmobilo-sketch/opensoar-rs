// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Übersetzung von IGC/IGCHeader.hpp.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IgcHeader {
    /// 3-letter manufacturer id (NUL-terminiert).
    pub manufacturer: [u8; 4],
    /// 3-letter logger id (NUL-terminiert).
    pub id: [u8; 4],
    /// The flight number on that day.
    pub flight: u32,
}

impl IgcHeader {
    pub const fn zeroed() -> Self {
        Self { manufacturer: [0; 4], id: [0; 4], flight: 0 }
    }
}
