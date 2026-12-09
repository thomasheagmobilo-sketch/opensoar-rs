// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! FLARM/Color.hpp und ColorDatabase.hpp
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlarmColor {
    None = 0,
    Green = 1,
    Blue = 2,
    Yellow = 3,
    Magenta = 4,
}

#[derive(Clone, Debug, Default)]
pub struct FlarmColorDatabase {
    data: BTreeMap<u32, FlarmColor>,
}

impl FlarmColorDatabase {
    pub fn iter(&self) -> impl Iterator<Item = (&u32, &FlarmColor)> {
        self.data.iter()
    }

    pub fn get(&self, id: u32) -> FlarmColor {
        self.data.get(&id).copied().unwrap_or(FlarmColor::None)
    }

    pub fn set(&mut self, id: u32, color: FlarmColor) {
        self.data.insert(id, color);
    }

    pub fn remove(&mut self, id: u32) {
        self.data.remove(&id);
    }
}
