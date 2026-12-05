// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use std::collections::VecDeque;

#[derive(Clone, Copy, Debug)]
pub struct Sample {
    pub x: f64,
    pub y: f64,
}

pub struct DifferentialWindowFilter<const N: usize> {
    buffer: VecDeque<Sample>,
}

impl<const N: usize> DifferentialWindowFilter<N> {
    #[allow(clippy::new_without_default)] // API 1:1 zu C++-Konstruktor
    pub fn new() -> Self {
        Self {
            buffer: VecDeque::new(),
        }
    }

    pub fn clear(&mut self) {
        self.buffer.clear();
    }

    pub fn is_empty(&self) -> bool {
        self.buffer.is_empty()
    }

    pub fn get_first_x(&self) -> f64 {
        self.buffer.front().unwrap().x
    }

    pub fn get_last_x(&self) -> f64 {
        self.buffer.back().unwrap().x
    }

    pub fn get_delta_x(&self) -> f64 {
        self.get_last_x() - self.get_first_x()
    }

    pub fn get_delta_x_checked(&self) -> f64 {
        if self.is_empty() { -1.0 } else { self.get_delta_x() }
    }

    pub fn get_delta_y(&self) -> f64 {
        self.buffer.back().unwrap().y - self.buffer.front().unwrap().y
    }

    /// C++ OverwritingRingBuffer<Sample, N> hält höchstens N-1 Einträge
    /// (ein Feld bleibt zur Voll/Leer-Unterscheidung frei, OverwritingRingBuffer.hpp).
    pub fn push(&mut self, x: f64, y: f64) {
        self.buffer.push_back(Sample { x, y });
        if self.buffer.len() > N.saturating_sub(1) {
            self.buffer.pop_front();
        }
    }

    pub fn has_enough_data(&self, min_delta_x: f64) -> bool {
        !self.is_empty() && self.get_delta_x() >= min_delta_x
    }

    pub fn derive_average(&self) -> f64 {
        let delta_x = self.get_delta_x();
        let delta_y = self.get_delta_y();
        delta_y / delta_x
    }
}
