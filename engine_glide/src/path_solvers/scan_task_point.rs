// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ScanTaskPoint {
    value: u32,
}

impl ScanTaskPoint {
    pub fn new(stage_number: u32, point_index: u32) -> Self {
        Self {
            value: (stage_number << 16) | point_index,
        }
    }

    pub fn key(&self) -> u32 {
        self.value
    }

    pub fn get_stage_number(&self) -> u32 {
        self.value >> 16
    }

    pub fn get_point_index(&self) -> u32 {
        self.value & 0xffff
    }

    pub fn set_point_index(&mut self, i: u32) {
        self.value = (self.value & 0xffff0000) | i;
    }

    pub fn increment_point_index(&mut self) {
        self.value = self.value.wrapping_add(1);
    }

    pub fn is_first(&self) -> bool {
        self.get_stage_number() == 0
    }
}
