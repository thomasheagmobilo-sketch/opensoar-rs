// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::calendar::{
    SystemClock, broken_to_unix, now_local, now_utc, unix_to_broken,
};
use crate::time::{BrokenDate, BrokenTime};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BrokenDateTime {
    pub date: BrokenDate,
    pub time: BrokenTime,
}

impl BrokenDateTime {
    pub const fn new(
        year: u32,
        month: u32,
        day: u32,
        hour: u32,
        minute: u32,
        second: u32,
    ) -> Self {
        Self {
            date: BrokenDate::new(year, month, day),
            time: BrokenTime::new(hour, minute, second),
        }
    }

    pub const fn from_parts(
        year: u16,
        month: u8,
        day: u8,
        hour: u8,
        minute: u8,
        second: u8,
        day_of_week: i8,
    ) -> Self {
        let mut result = Self::new(
            year as u32,
            month as u32,
            day as u32,
            hour as u32,
            minute as u32,
            second as u32,
        );
        result.date.day_of_week = day_of_week;
        result
    }

    pub const fn from_date_time(date: BrokenDate, time: BrokenTime) -> Self {
        Self { date, time }
    }

    pub const fn from_date(date: BrokenDate) -> Self {
        Self {
            date,
            time: BrokenTime::new(0, 0, 0),
        }
    }

    pub const fn invalid() -> Self {
        Self::from_date_time(BrokenDate::invalid(), BrokenTime::invalid())
    }

    pub fn from_unix_time(t: i64) -> Self {
        unix_to_broken(t)
    }

    pub fn to_time_point(&self) -> i64 {
        broken_to_unix(self)
    }

    pub fn now_utc<C: SystemClock>() -> Self {
        now_utc::<C>()
    }

    pub fn now_local<C: SystemClock>(utc_offset_seconds: i64) -> Self {
        now_local::<C>(utc_offset_seconds)
    }

    pub const fn is_date_plausible(&self) -> bool {
        self.date.is_plausible()
    }

    pub const fn is_time_plausible(&self) -> bool {
        self.time.is_plausible()
    }

    pub const fn is_plausible(&self) -> bool {
        self.is_date_plausible() && self.is_time_plausible()
    }

    pub const fn at_midnight(&self) -> Self {
        Self::from_date_time(self.date, BrokenTime::midnight())
    }

    pub fn add_seconds(&self, delta: i64) -> Self {
        let ns = self.to_time_point().wrapping_mul(crate::time::SYSTEM_CLOCK_TICKS_PER_SEC)
            .wrapping_add(delta.wrapping_mul(crate::time::SYSTEM_CLOCK_TICKS_PER_SEC));
        Self::from_unix_time(ns / crate::time::SYSTEM_CLOCK_TICKS_PER_SEC)
    }

    pub fn sub_seconds(&self, delta: i64) -> Self {
        let ns = self.to_time_point().wrapping_mul(crate::time::SYSTEM_CLOCK_TICKS_PER_SEC)
            .wrapping_sub(delta.wrapping_mul(crate::time::SYSTEM_CLOCK_TICKS_PER_SEC));
        Self::from_unix_time(ns / crate::time::SYSTEM_CLOCK_TICKS_PER_SEC)
    }

    pub fn difference(&self, other: &Self) -> i64 {
        self.to_time_point() - other.to_time_point()
    }
}
