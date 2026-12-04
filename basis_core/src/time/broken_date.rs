// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use std::cmp::Ordering;

use crate::calendar::{days_from_civil, days_in_month};
use crate::time::BrokenTime;

#[derive(Clone, Copy, Debug)]
pub struct BrokenDate {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub day_of_week: i8,
}

impl PartialEq for BrokenDate {
    fn eq(&self, other: &Self) -> bool {
        self.year == other.year && self.month == other.month && self.day == other.day
    }
}

impl PartialOrd for BrokenDate {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        (self.year, self.month, self.day).partial_cmp(&(other.year, other.month, other.day))
    }
}

impl BrokenDate {
    pub const fn new(year: u32, month: u32, day: u32) -> Self {
        Self {
            year: year as u16,
            month: month as u8,
            day: day as u8,
            day_of_week: -1,
        }
    }

    pub const fn invalid() -> Self {
        Self::new(0, 0, 0)
    }

    pub fn clear(&mut self) {
        self.year = 0;
    }

    pub const fn is_plausible(&self) -> bool {
        self.year >= 1800
            && self.year <= 2500
            && self.month >= 1
            && self.month <= 12
            && self.day >= 1
            && self.day <= 31
    }

    pub fn increment_day(&mut self) {
        assert!(self.is_plausible());
        let max_day = days_in_month(self.month as u32, self.year as u32);
        self.day += 1;
        if self.day as u32 > max_day {
            self.day = 1;
            self.month += 1;
            if self.month > 12 {
                self.month = 1;
                self.year += 1;
            }
        }
        if self.day_of_week >= 0 {
            self.day_of_week += 1;
            if self.day_of_week >= 7 {
                self.day_of_week = 0;
            }
        }
    }

    pub fn decrement_day(&mut self) {
        assert!(self.is_plausible());
        self.day -= 1;
        if self.day < 1 {
            self.month -= 1;
            if self.month < 1 {
                self.year -= 1;
                self.month = 12;
            }
            self.day = days_in_month(self.month as u32, self.year as u32) as u8;
        }
    }

    pub fn days_since(&self, other: &BrokenDate) -> i32 {
        let midnight = BrokenTime::midnight();
        let a = days_from_civil(
            self.year as i64,
            self.month as i64,
            self.day as i64,
        ) * 86400
            + midnight.duration_since_midnight();
        let b = days_from_civil(
            other.year as i64,
            other.month as i64,
            other.day as i64,
        ) * 86400
            + midnight.duration_since_midnight();
        let a_ns = a.wrapping_mul(crate::time::SYSTEM_CLOCK_TICKS_PER_SEC);
        let b_ns = b.wrapping_mul(crate::time::SYSTEM_CLOCK_TICKS_PER_SEC);
        ((a_ns.wrapping_sub(b_ns) / 24) / (3600 * crate::time::SYSTEM_CLOCK_TICKS_PER_SEC)) as i32
    }

    pub fn from_julian_date(julian_date: u32) -> Self {
        let mut result = Self::new(0, 0, 0);
        let a = julian_date as i64 + 32044;
        let b = (4 * a + 3) / 146097;
        let c = a - (146097 * b) / 4;
        let d = (4 * c + 3) / 1461;
        let e = c - (1461 * d) / 4;
        let mut m = (5 * e + 2) / 153;

        result.day = (e - (153 * m + 2) / 5 + 1) as u8;
        result.month = (m + 3 - 12 * (m / 10)) as u8;
        result.year = (100 * b + d - 4800 + (m / 10)) as u16;

        m = result.month as i64;
        let mut y = result.year as i64;
        if m < 3 {
            m += 12;
            y -= 1;
        }
        let k = y % 100;
        let j = y / 100;
        let day_of_week =
            (result.day as i64 + (13 * (m + 1)) / 5 + k + (k / 4) + (j / 4) - 2 * j) % 7;
        result.day_of_week = ((day_of_week + 6) % 7) as i8;
        result
    }
}
