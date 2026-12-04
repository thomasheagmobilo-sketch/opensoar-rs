// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BrokenTime {
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
}

impl BrokenTime {
    pub const fn new(hour: u32, minute: u32, second: u32) -> Self {
        Self { hour: hour as u8, minute: minute as u8, second: second as u8 }
    }

    pub const fn midnight() -> Self {
        Self::new(0, 0, 0)
    }

    pub const fn invalid() -> Self {
        Self::new(24, 60, 60)
    }

    pub const fn is_plausible(&self) -> bool {
        (self.hour as u32) < 24 && (self.minute as u32) < 60 && (self.second as u32) < 60
    }

    pub const fn get_second_of_day(&self) -> u32 {
        self.hour as u32 * 3600 + self.minute as u32 * 60 + self.second as u32
    }

    pub const fn duration_since_midnight(&self) -> i64 {
        self.get_second_of_day() as i64
    }

    pub fn from_second_of_day(second_of_day: u32) -> Self {
        assert!(second_of_day < 3600 * 24);
        let hour = second_of_day / 3600;
        let second_of_hour = second_of_day % 3600;
        Self::new(hour, second_of_hour / 60, second_of_hour % 60)
    }

    pub fn from_second_of_day_checked(second_of_day: u32) -> Self {
        Self::from_second_of_day(second_of_day % (3600 * 24))
    }

    pub fn from_minute_of_day(minute_of_day: u32) -> Self {
        assert!(minute_of_day < 60 * 24);
        Self::new(minute_of_day / 60, minute_of_day % 60, 0)
    }

    pub fn from_minute_of_day_checked(minute_of_day: u32) -> Self {
        Self::from_minute_of_day(minute_of_day % (60 * 24))
    }

    pub fn from_since_midnight(seconds: i64) -> Self {
        Self::from_second_of_day(seconds as u32)
    }

    pub fn from_since_midnight_checked(seconds: i64) -> Self {
        Self::from_second_of_day_checked(seconds as u32)
    }

    pub fn add_seconds(&self, delta: i64) -> Self {
        assert!(self.is_plausible());
        let mut d = delta + self.duration_since_midnight();
        while d < 0 {
            d += 3600 * 24;
        }
        Self::from_second_of_day_checked(d as u32)
    }

    pub fn sub_seconds(&self, delta: i64) -> Self {
        self.add_seconds(-delta)
    }
}
