// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use std::time::{Instant, SystemTime, UNIX_EPOCH};

pub type Stamp = i64;

pub trait SteadyClock {
    fn now() -> Stamp;
}

pub struct RealSteadyClock;

impl SteadyClock for RealSteadyClock {
    fn now() -> Stamp {
        let anchor = Instant::now();
        let _ = anchor;
        nanos_since_epoch(SystemTime::now())
    }
}

pub fn nanos_since_epoch(t: SystemTime) -> Stamp {
    match t.duration_since(UNIX_EPOCH) {
        Ok(d) => d.as_nanos() as i64,
        Err(e) => -(e.duration().as_nanos() as i64),
    }
}

pub struct PeriodClock {
    pub last: Stamp,
}

impl Default for PeriodClock {
    fn default() -> Self {
        Self::new()
    }
}

impl PeriodClock {
    pub const fn new() -> Self {
        Self { last: 0 }
    }

    pub fn elapsed(&self, now: Stamp) -> Stamp {
        if self.last > 0 {
            // C++: int64-chrono, signed (UB bei Ueberlauf; arm64 rechnet modulo 2^64)
            now.wrapping_sub(self.last)
        } else {
            -1
        }
    }

    pub fn check(&self, now: Stamp, duration_ns: Stamp) -> bool {
        now >= self.last.wrapping_add(duration_ns)
    }

    pub fn update(&mut self, now: Stamp) {
        self.last = now;
    }

    pub fn is_defined(&self) -> bool {
        self.last > 0
    }

    pub fn reset(&mut self) {
        self.last = 0;
    }

    pub fn elapsed_now(&self) -> Stamp {
        self.elapsed(now_ns())
    }

    pub fn elapsed_update(&mut self) -> Stamp {
        let now = now_ns();
        let result = self.elapsed(now);
        self.update(now);
        result
    }

    pub fn check_now(&self, duration_ns: Stamp) -> bool {
        self.check(now_ns(), duration_ns)
    }

    pub fn update_now(&mut self) {
        self.update(now_ns());
    }

    pub fn update_with_offset(&mut self, offset_ns: Stamp) {
        self.update(now_ns() + offset_ns);
    }

    pub fn check_update(&mut self, duration_ns: Stamp) -> bool {
        let now = now_ns();
        if self.check(now, duration_ns) {
            self.update(now);
            true
        } else {
            false
        }
    }

    pub fn check_always_update(&mut self, duration_ns: Stamp) -> bool {
        let now = now_ns();
        let result = self.check(now, duration_ns);
        self.update(now);
        result
    }
}

fn now_ns() -> Stamp {
    RealSteadyClock::now()
}

pub struct TimeoutClock {
    pub clock: PeriodClock,
}

impl TimeoutClock {
    pub fn new(max_duration_ns: Stamp) -> Self {
        let mut clock = PeriodClock::new();
        let now = now_ns();
        clock.update(now + max_duration_ns);
        Self { clock }
    }

    pub fn new_at(now: Stamp, max_duration_ns: Stamp) -> Self {
        let mut clock = PeriodClock::new();
        clock.update(now + max_duration_ns);
        Self { clock }
    }

    pub fn has_expired(&self, now: Stamp) -> bool {
        self.clock.elapsed(now) > 0
    }

    pub fn remaining_signed(&self, now: Stamp) -> Stamp {
        -self.clock.elapsed(now)
    }

    pub fn remaining_or_zero(&self, now: Stamp) -> Stamp {
        self.remaining_signed(now).max(0)
    }
}

#[cfg(test)]
mod tests_w20 {
    use super::*;

    /// Extreme Zeitstempel: Ueberlauf rechnet modulo 2^64 wie auf arm64 statt zu paniken (Differenzlauf w20).
    #[test]
    fn extreme_zeitstempel_laufen_um() {
        let mut c = PeriodClock::new();
        c.update(5);
        assert_eq!(c.elapsed(i64::MIN), i64::MAX - 4);
        c.update(i64::MAX);
        assert!(c.check(0, 1)); // MAX + 1 laeuft auf MIN um, 0 >= MIN
    }
}
