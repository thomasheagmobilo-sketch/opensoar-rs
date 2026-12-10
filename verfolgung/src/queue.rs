// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Tracking/SkyLines/Queue.hpp mit util/OverwritingRingBuffer.hpp

use crate::protocol::{FIX_SIZE, FixPacket, be32};

const MIN_PERIOD_MS: u32 = 25000;
const SIZE: usize = 256;

/// OverwritingRingBuffer<FixPacket, 256>: haelt hoechstens 255 Eintraege.
pub struct Queue {
    data: Vec<FixPacket>,
    head: usize,
    tail: usize,
}

#[allow(clippy::new_without_default)] // kein Default im Original
impl Queue {
    pub fn new() -> Self {
        Self { data: vec![[0u8; FIX_SIZE]; SIZE], head: 0, tail: 0 }
    }

    fn next(i: usize) -> usize {
        (i + 1) % SIZE
    }

    fn previous(i: usize) -> usize {
        if i > 0 { i - 1 } else { SIZE - 1 }
    }

    pub fn is_empty(&self) -> bool {
        self.head == self.tail
    }

    pub fn push(&mut self, packet: &FixPacket) {
        if !self.is_empty() {
            let last = be32(&self.data[Self::previous(self.tail)], 20);
            let t = be32(packet, 20);
            // FromBE32(..) + MIN_PERIOD_MS rechnet in unsigned 32 Bit (Umlauf wie C++)
            if t > last && t < last.wrapping_add(MIN_PERIOD_MS) {
                return;
            }
        }
        self.data[self.tail] = *packet;
        self.tail = Self::next(self.tail);
        if self.tail == self.head {
            self.head = Self::next(self.head);
        }
    }

    pub fn peek(&self) -> &FixPacket {
        &self.data[self.head]
    }

    pub fn pop(&mut self) -> FixPacket {
        let v = self.data[self.head];
        self.head = Self::next(self.head);
        v
    }
}
