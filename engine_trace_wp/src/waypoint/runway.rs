// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use math_core::{Angle, iround};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Runway {
    direction: i16,
    length: u16,
}

impl Runway {
    pub const fn null() -> Self {
        Self { direction: -1, length: 0 }
    }

    pub fn is_direction_defined(&self) -> bool {
        self.direction >= 0
    }

    pub fn is_length_defined(&self) -> bool {
        self.length > 0
    }

    pub fn clear(&mut self) {
        self.clear_direction();
        self.length = 0;
    }

    pub fn clear_direction(&mut self) {
        self.direction = -1;
    }

    pub fn set_direction(&mut self, direction: Angle) {
        self.direction = iround(direction.as_bearing().degrees_value()) as i16;
    }

    pub fn set_direction_degrees(&mut self, degrees: u32) {
        assert!(degrees < 360);
        self.direction = degrees as i16;
    }

    pub fn get_direction(&self) -> Angle {
        assert!(self.is_direction_defined());
        Angle::degrees(self.direction as f64)
    }

    pub fn get_direction_degrees(&self) -> u32 {
        assert!(self.is_direction_defined());
        self.direction as u32
    }

    pub fn get_direction_name(&self) -> u32 {
        assert!(self.is_direction_defined());
        ((self.direction as i32 + 5) / 10) as u32
    }

    pub fn set_length(&mut self, length: u32) {
        self.length = length as u16;
    }

    pub fn get_length(&self) -> u32 {
        assert!(self.is_length_defined());
        self.length as u32
    }
}
