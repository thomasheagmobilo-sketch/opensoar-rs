// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::time::TimeStamp;

const INVALID: u32 = u16::MAX as u32;
const MAX: u32 = 24 * 60;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoughTime {
    pub value: u32,
}

impl RoughTime {
    pub fn new(hour: u32, minute: u32) -> Self {
        Self {
            value: hour * 60 + minute,
        }
    }

    pub fn from_minute_of_day(mod_value: u32) -> Self {
        assert!(mod_value < MAX);
        Self { value: mod_value }
    }

    pub fn from_since_midnight(seconds: i64) -> Self {
        Self::from_minute_of_day((seconds / 60) as u32)
    }

    pub fn from_minute_of_day_checked_int(mod_value: i32) -> Self {
        let mut value = mod_value;
        while value < 0 {
            value += MAX as i32;
        }
        Self::from_minute_of_day_checked(value as u32)
    }

    pub fn from_since_midnight_checked(seconds: i64) -> Self {
        Self::from_minute_of_day_checked_int((seconds / 60) as i32)
    }

    pub fn from_minute_of_day_checked(mod_value: u32) -> Self {
        Self {
            value: mod_value % MAX,
        }
    }

    pub fn from_second_of_day_checked(sod: u32) -> Self {
        Self::from_minute_of_day_checked(sod / 60)
    }

    pub fn from_stamp(t: TimeStamp) -> Self {
        Self::from_minute_of_day_checked_int(((t.value / 60.0) as i64) as i32)
    }

    pub fn invalid() -> Self {
        Self { value: INVALID }
    }

    pub fn set_invalid(&mut self) {
        self.value = INVALID;
    }

    pub fn is_valid(&self) -> bool {
        self.value != INVALID
    }

    pub fn get_hour(&self) -> u32 {
        self.value / 60
    }

    pub fn get_minute(&self) -> u32 {
        self.value % 60
    }

    pub fn get_minute_of_day(&self) -> u32 {
        self.value
    }

    pub fn increment(&mut self) {
        assert!(self.is_valid());
        assert!(self.value < MAX);
        self.value = (self.value + 1) % MAX;
    }

    pub fn decrement(&mut self) {
        assert!(self.is_valid());
        assert!(self.value < MAX);
        self.value = (self.value + MAX - 1) % MAX;
    }

    pub fn to_stamp(&self) -> TimeStamp {
        TimeStamp::new(self.value as f64 * 60.0)
    }

    pub fn less_than(&self, other: Self) -> bool {
        ((MAX as i64 - 1 + other.value as i64 - self.value as i64) % MAX as i64) < (MAX / 2) as i64
    }

    pub fn greater_than(&self, other: Self) -> bool {
        other.less_than(*self)
    }

    pub fn less_equal(&self, other: Self) -> bool {
        !self.greater_than(other)
    }

    pub fn greater_equal(&self, other: Self) -> bool {
        !self.less_than(other)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoughTimeSpan {
    pub start: RoughTime,
    pub end: RoughTime,
}

impl RoughTimeSpan {
    pub const fn new(start: RoughTime, end: RoughTime) -> Self {
        Self { start, end }
    }

    pub const fn invalid() -> Self {
        Self {
            start: RoughTime { value: INVALID },
            end: RoughTime { value: INVALID },
        }
    }

    pub const fn is_defined(&self) -> bool {
        self.start.value != INVALID || self.end.value != INVALID
    }

    pub fn has_begun(&self, now: RoughTime) -> bool {
        !self.start.is_valid() || now.greater_equal(self.start)
    }

    pub fn has_ended(&self, now: RoughTime) -> bool {
        self.end.is_valid() && now.greater_equal(self.end)
    }

    pub fn is_inside(&self, now: RoughTime) -> bool {
        self.has_begun(now) && !self.has_ended(now)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoughTimeDelta {
    pub minutes: i16,
}

impl RoughTimeDelta {
    pub const fn from_minutes(value: i32) -> Self {
        Self { minutes: value as i16 }
    }

    pub const fn from_seconds(value: i32) -> Self {
        Self { minutes: (value / 60) as i16 }
    }

    pub const fn from_hours(value: i32) -> Self {
        Self { minutes: (value * 60) as i16 }
    }

    pub const fn from_duration(seconds: i64) -> Self {
        Self { minutes: (seconds / 60) as i16 }
    }

    pub const fn as_minutes(&self) -> i32 {
        self.minutes as i32
    }

    pub const fn as_seconds(&self) -> i32 {
        self.minutes as i32 * 60
    }

    pub const fn neg(&self) -> Self {
        Self {
            minutes: (-self.minutes as i32) as i16,
        }
    }
}

pub fn rough_time_plus(t: RoughTime, delta: RoughTimeDelta) -> RoughTime {
    if !t.is_valid() {
        return t;
    }
    let value = t.get_minute_of_day() as i32 + delta.as_minutes();
    RoughTime::from_minute_of_day_checked_int(value)
}

pub fn rough_time_minus(t: RoughTime, delta: RoughTimeDelta) -> RoughTime {
    rough_time_plus(t, delta.neg())
}
