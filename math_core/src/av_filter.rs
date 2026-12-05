// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

pub struct AvFilter<const MAX: usize> {
    x: Vec<f64>,
}

impl<const MAX: usize> AvFilter<MAX> {
    #[allow(clippy::new_without_default)] // API 1:1 zu C++-Konstruktor
    pub fn new() -> Self {
        Self { x: Vec::with_capacity(MAX) }
    }

    pub fn capacity(&self) -> usize {
        MAX
    }

    pub fn update(&mut self, x0: f64) -> bool {
        if self.x.len() < MAX {
            self.x.push(x0);
        }
        self.x.len() == MAX
    }

    pub fn average(&self) -> f64 {
        assert!(!self.x.is_empty());
        // std::accumulate(..., 0.0): Startwert +0.0 (Iterator::sum startet bei -0.0)
        let sum: f64 = self.x.iter().fold(0.0, |a, b| a + b);
        sum / self.x.len() as f64
    }

    pub fn reset(&mut self) {
        self.x.clear();
    }
}
