// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::time::{BrokenDate, BrokenTime, TimeStamp};

const ONE_DAY: f64 = 24.0 * 3600.0;
const ONE_HOUR: f64 = 3600.0;

pub struct WrapClock {
    pub last_day: u32,
    pub last_stamp: TimeStamp,
    pub last_input_date: BrokenDate,
    pub last_output_date: BrokenDate,
    pub last_time: BrokenTime,
}

impl Default for WrapClock {
    fn default() -> Self {
        Self::new()
    }
}

impl WrapClock {
    pub fn new() -> Self {
        let mut result = Self {
            last_day: 0,
            last_stamp: TimeStamp::new(0.0),
            last_input_date: BrokenDate::invalid(),
            last_output_date: BrokenDate::invalid(),
            last_time: BrokenTime::invalid(),
        };
        result.reset();
        result
    }

    pub fn reset(&mut self) {
        self.last_day = 0;
        self.last_stamp = TimeStamp::undefined();
        self.last_input_date = BrokenDate::invalid();
        self.last_output_date = BrokenDate::invalid();
        self.last_time = BrokenTime::invalid();
    }

    pub fn normalise(
        &mut self,
        mut stamp: TimeStamp,
        date: &mut BrokenDate,
        time: &BrokenTime,
    ) -> TimeStamp {
        assert!(stamp.is_defined());
        assert!(time.is_plausible());

        let mut days = 0;
        if date.is_plausible() {
            if self.last_input_date.is_plausible()
                && date.days_since(&self.last_input_date) < 0
            {
                self.reset();
            }

            if self.last_output_date.is_plausible() {
                days = date.days_since(&self.last_output_date);
                if days > 0 {
                    self.last_day += days as u32;
                    self.last_output_date = *date;
                    if days == 1
                        && self.last_stamp.value >= ONE_DAY - 60.0
                        && stamp.value >= self.last_stamp.value
                    {
                        stamp = TimeStamp::new(0.0);
                    }
                } else if days < 0 && !self.last_input_date.is_plausible() {
                    self.reset();
                }
            }
        }

        self.last_input_date = *date;

        if stamp.value < self.last_stamp.value && days <= 0 {
            assert!(self.last_stamp.is_defined());

            if stamp.value < ONE_HOUR && self.last_stamp.value >= ONE_DAY - ONE_HOUR {
                self.last_day += 1;
                if date.is_plausible() {
                    date.increment_day();
                }
                if self.last_output_date.is_plausible() {
                    self.last_output_date.increment_day();
                }
            } else if stamp.value + 2.0 >= self.last_stamp.value {
                stamp = self.last_stamp;
            } else if stamp.value + 12.0 * ONE_HOUR < self.last_stamp.value {
                self.reset();
            }
        } else if days == -1 && self.last_output_date.is_plausible() {
            *date = self.last_output_date;
        }

        self.last_stamp = stamp;
        if !self.last_output_date.is_plausible() {
            self.last_output_date = *date;
        }
        self.last_time = *time;

        TimeStamp::new(stamp.value + self.last_day as f64 * ONE_DAY)
    }
}
