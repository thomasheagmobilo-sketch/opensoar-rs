// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use basis_core::TimeStamp;

#[derive(Clone, Copy, Debug)]
pub struct MoreData {
    pub brutto_vario: f64,
    pub netto_vario: f64,
    pub clock: TimeStamp,
}

#[derive(Clone, Copy, Debug)]
pub struct TraceVariableHistory {
    pub data: [f64; 30],
    pub head: usize,
    pub tail: usize,
}

impl TraceVariableHistory {
    pub const CAPACITY: usize = 30;

    #[allow(clippy::new_without_default)] // API 1:1 zu C++-Konstruktor
    pub const fn new() -> Self {
        Self {
            data: [0.0; Self::CAPACITY],
            head: 0,
            tail: 0,
        }
    }

    fn next(i: usize) -> usize {
        (i + 1) % Self::CAPACITY
    }

    fn previous(i: usize) -> usize {
        if i > 0 {
            i - 1
        } else {
            Self::CAPACITY - 1
        }
    }

    pub fn push(&mut self, value: f64) {
        self.data[self.tail] = value;
        self.tail = Self::next(self.tail);
        if self.tail == self.head {
            self.head = Self::next(self.head);
        }
    }

    pub fn clear(&mut self) {
        self.head = 0;
        self.tail = 0;
    }

    pub fn len(&self) -> usize {
        (self.tail + Self::CAPACITY - self.head) % Self::CAPACITY
    }

    pub fn is_empty(&self) -> bool {
        self.head == self.tail
    }

    pub const fn capacity() -> usize {
        Self::CAPACITY
    }

    pub fn last(&self) -> f64 {
        self.data[Self::previous(self.tail)]
    }

    pub fn peek(&self) -> f64 {
        self.data[self.head]
    }

    pub fn shift(&mut self) -> f64 {
        let value = self.peek();
        self.head = Self::next(self.head);
        value
    }

    pub fn pop(&mut self) -> f64 {
        self.tail = Self::previous(self.tail);
        self.data[self.tail]
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Validity {
    pub last: u64,
}

impl Validity {
    #[allow(clippy::new_without_default)] // API 1:1 zu C++-Konstruktor
    pub const fn new() -> Self {
        Self { last: 0 }
    }

    pub fn update(&mut self, clock: TimeStamp) {
        self.last = (clock.value * 64.0) as u64;
    }

    pub const fn clear(&mut self) {
        self.last = 0;
    }

    pub const fn is_valid(&self) -> bool {
        self.last > 0
    }

    pub const fn to_integer(&self) -> u64 {
        self.last
    }
}

impl From<TimeStamp> for Validity {
    fn from(clock: TimeStamp) -> Self {
        let mut validity = Self::new();
        validity.update(clock);
        validity
    }
}

#[derive(Clone, Copy, Debug)]
pub struct TraceHistory {
    pub brutto_vario: TraceVariableHistory,
    pub netto_vario: TraceVariableHistory,
    pub circling_average: TraceVariableHistory,
    pub vario_available: Validity,
    pub circling_available: Validity,
}

impl TraceHistory {
    #[allow(clippy::new_without_default)] // API 1:1 zu C++-Konstruktor
    pub const fn new() -> Self {
        Self {
            brutto_vario: TraceVariableHistory::new(),
            netto_vario: TraceVariableHistory::new(),
            circling_average: TraceVariableHistory::new(),
            vario_available: Validity::new(),
            circling_available: Validity::new(),
        }
    }

    pub fn append(&mut self, basic: &MoreData) {
        self.brutto_vario.push(basic.brutto_vario);
        self.netto_vario.push(basic.netto_vario);
        self.vario_available.update(basic.clock);
    }

    pub fn clear(&mut self) {
        self.brutto_vario.clear();
        self.netto_vario.clear();
        self.circling_average.clear();
        self.vario_available.clear();
        self.circling_available.clear();
    }
}

