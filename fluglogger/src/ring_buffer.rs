// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! util/OverwritingRingBuffer.hpp: feste Größe, überschreibt den ältesten Eintrag, hält höchstens
//! `SIZE - 1` Einträge (wegen der Unterscheidung voll/leer).

pub struct OverwritingRingBuffer<T: Clone, const SIZE: usize> {
    data: Vec<Option<T>>,
    head: usize,
    tail: usize,
}

impl<T: Clone, const SIZE: usize> OverwritingRingBuffer<T, SIZE> {
    pub fn new() -> Self {
        Self { data: vec![None; SIZE], head: 0, tail: 0 }
    }

    fn next(i: usize) -> usize {
        (i + 1) % SIZE
    }

    pub fn is_empty(&self) -> bool {
        self.head == self.tail
    }

    pub fn clear(&mut self) {
        self.head = 0;
        self.tail = 0;
    }

    pub fn peek(&self) -> &T {
        assert!(!self.is_empty());
        self.data[self.head].as_ref().expect("belegter Slot")
    }

    pub fn shift(&mut self) -> T {
        let value = self.peek().clone();
        self.head = Self::next(self.head);
        value
    }

    pub fn push(&mut self, value: T) {
        self.data[self.tail] = Some(value);
        self.tail = Self::next(self.tail);
        if self.tail == self.head {
            // voll: den ältesten Eintrag verwerfen
            self.head = Self::next(self.head);
        }
    }

}

impl<T: Clone, const SIZE: usize> Default for OverwritingRingBuffer<T, SIZE> {
    fn default() -> Self {
        Self::new()
    }
}
