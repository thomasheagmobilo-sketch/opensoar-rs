// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! RateLimitedBlackboardListener.hpp/.cpp samt `RateLimiter` (Periode, Verzögerung, `UI::Timer`).
//! Zeit: `clock` (ns) ersetzt `steady_clock::now()`; der Timer wird nicht von einer Ereignisschleife
//! ausgelöst, sondern vom Aufrufer über `timer_due()`/`fire_timer()` (Aufzeichnung statt Asynchronität).
//! Das Original merkt sich Zeiger auf die zuletzt übergebenen Daten und liest sie beim `Run()`; hier
//! liefert der Aufrufer beim Auslösen die dann aktuellen Daten (im Original immer die des Blackboards).
use crate::blackboard_listener::{BlackboardListener, ListenerRef};
use crate::ui_settings::UiSettings;
use basis_core::time::period_clock::PeriodClock;
use computer::settings::ComputerSettings;
use computer::state::{DerivedInfo, MoreData};
use std::cell::Cell;
use std::rc::Rc;

pub struct RateLimiter {
    pub timer_pending: bool,
    pub timer_due_ns: i64,
    pub clock: PeriodClock,
    pub period: i64,
    pub delay: i64,
}

impl RateLimiter {
    /// `period = _period - _delay`
    pub fn new(period: i64, delay: i64) -> Self {
        assert!(period >= delay);
        Self { timer_pending: false, timer_due_ns: 0, clock: PeriodClock::new(), period: period - delay, delay }
    }

    pub fn trigger(&mut self, now: i64) {
        if self.timer_pending {
            return;
        }

        let mut schedule = self.delay;
        let elapsed = self.clock.elapsed(now);
        if elapsed >= 0 && elapsed < self.period {
            schedule += self.period - elapsed;
        }

        self.timer_pending = true;
        self.timer_due_ns = now + schedule;
    }

    pub fn cancel(&mut self) {
        self.timer_pending = false;
    }
}

pub struct RateLimitedBlackboardListener {
    next: ListenerRef,
    now: Rc<Cell<i64>>,
    limiter: RateLimiter,
    basic: bool,
    basic2: bool,
    calculated: bool,
}

impl RateLimitedBlackboardListener {
    pub fn new(next: ListenerRef, now: Rc<Cell<i64>>, period: i64, delay: i64) -> Self {
        Self { next, now, limiter: RateLimiter::new(period, delay), basic: false, basic2: false, calculated: false }
    }

    pub fn cancel(&mut self) {
        self.limiter.cancel();
    }

    pub fn timer_pending(&self) -> bool {
        self.limiter.timer_pending
    }

    pub fn timer_due(&self) -> Option<i64> {
        if self.limiter.timer_pending { Some(self.limiter.timer_due_ns) } else { None }
    }

    /// `RateLimiter::OnTimer()`: `clock.Update(); Run();`
    pub fn fire_timer(&mut self, basic: &MoreData, calculated: &DerivedInfo) {
        self.limiter.timer_pending = false;
        self.limiter.clock.update(self.now.get());
        self.run(basic, calculated);
    }

    fn run(&mut self, basic: &MoreData, calculated: &DerivedInfo) {
        if self.basic {
            self.next.borrow_mut().on_gps_update(basic);
            self.basic = false;
        }

        if self.calculated {
            debug_assert!(self.basic2);
            self.next.borrow_mut().on_calculated_update(basic, calculated);
            self.basic2 = false;
            self.calculated = false;
        }
    }
}

impl BlackboardListener for RateLimitedBlackboardListener {
    fn on_gps_update(&mut self, _basic: &MoreData) {
        self.basic = true;
        self.limiter.trigger(self.now.get());
    }

    fn on_calculated_update(&mut self, _basic: &MoreData, _calculated: &DerivedInfo) {
        self.basic2 = true;
        self.calculated = true;
        self.limiter.trigger(self.now.get());
    }

    fn on_computer_settings_update(&mut self, settings: &ComputerSettings) {
        self.next.borrow_mut().on_computer_settings_update(settings);
    }

    fn on_ui_settings_update(&mut self, settings: &UiSettings) {
        self.next.borrow_mut().on_ui_settings_update(settings);
    }
}
