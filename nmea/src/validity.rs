// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Validity: Zeitstempel in 1/64-s-Ticks (uint32), wie NMEA/Validity.hpp.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Validity {
    pub last: u32,
}

use basis_core::TimeStamp;

/// std::chrono::duration_cast<Duration>(nanoseconds): ns * 64 / 1e9 (gekürzt 8/125000000), auf uint32.
pub fn max_age_ticks(ns: i64) -> u32 {
    (ns * 8 / 125_000_000) as u32
}

pub const SECOND: i64 = 1_000_000_000;
pub const MINUTE: i64 = 60 * SECOND;
pub const HOUR: i64 = 3600 * SECOND;

impl Validity {
    /// TimeStamp::Cast<Duration>: (uint32)(sekunden * 64.0); außerhalb des Bereichs sättigt `as` wie arm64.
    fn import(time: TimeStamp) -> u32 {
        (time.to_duration() * 64.0) as u32
    }

    pub fn clear(&mut self) {
        self.last = 0;
    }

    pub fn update(&mut self, now: TimeStamp) {
        self.last = Self::import(now);
    }

    pub fn to_integer(&self) -> u32 {
        self.last
    }

    pub fn is_valid(&self) -> bool {
        self.last > 0
    }

    pub fn expire(&mut self, now_ts: TimeStamp, max_age_ns: i64) -> bool {
        let now = Self::import(now_ts);
        let max_age = max_age_ticks(max_age_ns);
        if self.is_valid() && (now < self.last || now > self.last.wrapping_add(max_age)) {
            self.clear();
            true
        } else {
            false
        }
    }

    pub fn is_older_than(&self, now_ts: TimeStamp, max_age_ns: i64) -> bool {
        if !self.is_valid() {
            return true;
        }
        let now = Self::import(now_ts);
        let max_age = max_age_ticks(max_age_ns);
        now < self.last || now > self.last.wrapping_add(max_age)
    }

    /// Validity::GetTimeDifference: uint32-Ticks-Differenz (Wrap bei negativem Abstand wie im Original), in Sekunden.
    pub fn get_time_difference(&self, other: &Validity) -> f64 {
        debug_assert!(self.is_valid());
        debug_assert!(other.is_valid());
        f64::from(self.last.wrapping_sub(other.last)) / 64.0
    }

    pub fn modified(&self, other: &Validity) -> bool {
        self.last > other.last
    }

    pub fn complement(&mut self, other: &Validity) -> bool {
        if !self.is_valid() && other.is_valid() {
            *self = *other;
            true
        } else {
            false
        }
    }

    pub fn fix_time_warp(&mut self, current: &Validity, max_period_ns: i64) -> bool {
        if !self.is_valid() {
            return false;
        }
        let max_period = max_age_ticks(max_period_ns);
        if self.last.wrapping_add(max_period) < current.last || self.last > current.last {
            self.clear();
            return true;
        }
        false
    }
}
