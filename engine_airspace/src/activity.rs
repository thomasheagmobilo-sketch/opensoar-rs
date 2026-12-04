// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// AirspaceActivity.hpp: Bitmaske, Bit 0 = Sonntag ... Bit 6 = Samstag (Bitfeld-Reihenfolge von GCC/Clang, little endian).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AirspaceActivity {
    value: u8,
}

const SUNDAY: u8 = 1 << 0;
const MONDAY: u8 = 1 << 1;
const TUESDAY: u8 = 1 << 2;
const WEDNESDAY: u8 = 1 << 3;
const THURSDAY: u8 = 1 << 4;
const FRIDAY: u8 = 1 << 5;
const SATURDAY: u8 = 1 << 6;

impl AirspaceActivity {
    /// AirspaceActivity(): SetAll()
    pub const fn new() -> Self {
        Self { value: 0xFF }
    }

    pub fn from_day_of_week(day_of_week: i8) -> Self {
        let value = match day_of_week {
            0 => SUNDAY,
            1 => MONDAY,
            2 => TUESDAY,
            3 => WEDNESDAY,
            4 => THURSDAY,
            5 => FRIDAY,
            6 => SATURDAY,
            _ => 0xFF,
        };
        Self { value }
    }

    pub fn equals(&self, other: AirspaceActivity) -> bool {
        self.value == other.value
    }

    pub fn set_all(&mut self) {
        self.value = 0xFF;
    }

    pub fn set_weekdays(&mut self) {
        self.value = MONDAY | TUESDAY | WEDNESDAY | THURSDAY | FRIDAY;
    }

    pub fn set_weekend(&mut self) {
        self.value = SATURDAY | SUNDAY;
    }

    pub fn matches(&self, mask: AirspaceActivity) -> bool {
        self.value & mask.value != 0
    }
}

impl Default for AirspaceActivity {
    fn default() -> Self {
        Self::new()
    }
}
