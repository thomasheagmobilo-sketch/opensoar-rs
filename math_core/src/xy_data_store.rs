// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::fast_rotation::DoublePoint2D;

#[derive(Clone, Copy, Debug)]
pub struct Slot {
    pub point: DoublePoint2D,
    pub weight: f64,
}

pub struct XYDataStore {
    pub sum_xw: f64,
    pub sum_yw: f64,
    pub sum_weights: f64,
    y_max: f64,
    y_min: f64,
    x_min: f64,
    x_max: f64,
    sum_n: usize,
    slots: Vec<Slot>,
}

impl XYDataStore {
    #[allow(clippy::new_without_default)] // API 1:1 zu C++-Konstruktor
    pub fn new() -> Self {
        Self {
            sum_xw: 0.0,
            sum_yw: 0.0,
            sum_weights: 0.0,
            y_max: 0.0,
            y_min: 0.0,
            x_min: 0.0,
            x_max: 0.0,
            sum_n: 0,
            slots: Vec::new(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.sum_n == 0
    }

    pub fn has_result(&self) -> bool {
        self.sum_n >= 2
    }

    pub fn get_count(&self) -> usize {
        self.sum_n
    }

    pub fn store_reset(&mut self) {
        self.sum_n = 0;
        self.sum_xw = 0.0;
        self.sum_yw = 0.0;
        self.sum_weights = 0.0;
        self.slots.clear();
    }

    pub fn get_min_x(&self) -> f64 {
        assert!(!self.is_empty());
        self.x_min
    }

    pub fn get_max_x(&self) -> f64 {
        assert!(!self.is_empty());
        self.x_max
    }

    pub fn get_middle_x(&self) -> f64 {
        assert!(!self.is_empty());
        (self.x_min + self.x_max) / 2.0
    }

    pub fn get_min_y(&self) -> f64 {
        assert!(!self.is_empty());
        self.y_min
    }

    pub fn get_max_y(&self) -> f64 {
        assert!(!self.is_empty());
        self.y_max
    }

    pub fn get_slots(&self) -> &[Slot] {
        assert!(!self.is_empty());
        &self.slots
    }

    pub fn store_add(&mut self, x: f64, y: f64, weight: f64) {
        if self.is_empty() || y > self.y_max {
            self.y_max = y;
        }
        if self.is_empty() || y < self.y_min {
            self.y_min = y;
        }
        if self.is_empty() || x > self.x_max {
            self.x_max = x;
        }
        if self.is_empty() || x < self.x_min {
            self.x_min = x;
        }

        if self.slots.len() < 1000 {
            self.slots.push(Slot {
                point: DoublePoint2D::new(x, y),
                weight,
            });
        }
        self.sum_n += 1;
        self.sum_weights += weight;
        self.sum_xw += x * weight;
        self.sum_yw += y * weight;
    }

    pub fn store_remove(&mut self, i: usize) {
        assert!(i < self.sum_n);
        let pt = self.slots[i];
        let weight = pt.weight;
        self.sum_weights -= weight;
        self.sum_xw -= pt.point.x * weight;
        self.sum_yw -= pt.point.y * weight;
        self.slots.remove(i);
        self.sum_n -= 1;
    }
}
