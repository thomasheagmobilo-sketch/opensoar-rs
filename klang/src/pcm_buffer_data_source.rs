// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
use crate::pcm_synthesiser::PcmDataSource;
use std::collections::VecDeque;

/// PCMBufferDataSource.cpp: Warteschlange von Speicherpuffern (ohne Mutex). Die Daten werden kopiert statt als Span gehalten.
pub struct PcmBufferDataSource {
    queued_data: VecDeque<Vec<i16>>,
    offset: usize,
}

impl PcmBufferDataSource {
    pub fn new() -> Self {
        // im Original ist offset zunächst unbestimmt; Add() setzt es bei der ersten Aufnahme auf 0
        Self { queued_data: VecDeque::new(), offset: 0 }
    }

    /// Zahl der Puffer in der Warteschlange einschließlich des neuen.
    pub fn add(&mut self, data: &[i16]) -> u32 {
        self.queued_data.push_back(data.to_vec());
        let size = self.queued_data.len() as u32;
        if size == 1 {
            self.offset = 0;
        }
        size
    }

    pub fn clear(&mut self) {
        self.queued_data.clear();
    }
}

impl Default for PcmBufferDataSource {
    fn default() -> Self {
        Self::new()
    }
}

impl PcmDataSource for PcmBufferDataSource {
    fn is_big_endian(&self) -> bool {
        false
    }

    fn sample_rate(&self) -> u32 {
        44100
    }

    fn get_data(&mut self, buffer: &mut [i16], n: usize) -> usize {
        let mut copied = 0usize;
        while copied < n {
            let Some(cur) = self.queued_data.front() else { break };
            let available = cur.len() - self.offset;
            let max = n - copied;
            if available > max {
                buffer[copied..copied + max].copy_from_slice(&cur[self.offset..self.offset + max]);
                self.offset += max;
                return n;
            }
            buffer[copied..copied + available].copy_from_slice(&cur[self.offset..self.offset + available]);
            copied += available;
            self.queued_data.pop_front();
            self.offset = 0;
        }
        copied
    }
}
