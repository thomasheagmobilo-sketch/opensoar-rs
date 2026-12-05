// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::fast_rotation::DoublePoint2D;
use crate::util::uround;

pub struct Histogram {
    n_pts: usize,
    m: f64,
    b: f64,
    x_min: f64,
    x_max: f64,
    y_max: f64,
    slots: [DoublePoint2D; 61],
}

impl Histogram {
    const NUM_SLOTS: usize = 61;
    const SPREAD: f64 = 0.15;

    #[allow(clippy::new_without_default)] // API 1:1 zu C++-Konstruktor
    pub fn new() -> Self {
        Self {
            n_pts: 0,
            m: 0.0,
            b: 0.0,
            x_min: 0.0,
            x_max: 0.0,
            y_max: 0.0,
            slots: [DoublePoint2D { x: 0.0, y: 0.0 }; 61],
        }
    }

    pub fn empty(&self) -> bool {
        self.n_pts == 0
    }

    fn slot_number(&self, mut x: f64) -> usize {
        x -= self.b;
        if x <= 0.0 {
            return 0;
        }
        let mut i = uround(self.m * x) as usize;
        if i >= Self::NUM_SLOTS {
            i = Self::NUM_SLOTS - 1;
        }
        i
    }

    fn increment_slot(&mut self, i: usize, mag: f64) {
        self.slots[i].y += mag;
        self.y_max = self.slots[i].y.max(self.y_max);
    }

    pub fn update_histogram(&mut self, x: f64) {
        let i = self.slot_number(x);
        let mut mag = 1.0;

        if i > 0 {
            self.increment_slot(i - 1, Self::SPREAD);
            mag -= Self::SPREAD;
        }
        if i < Self::NUM_SLOTS - 1 {
            self.increment_slot(i + 1, Self::SPREAD);
            mag -= Self::SPREAD;
        }
        self.increment_slot(i, mag);
        self.n_pts += 1;

        // wie C++: x_min = std::min(x, x_min); x_max = std::max(x, x_max);
        // (Start bei 0 aus Reset/Clear, kein Sonderfall für den ersten Punkt)
        self.x_min = if self.x_min < x { self.x_min } else { x };
        self.x_max = if x < self.x_max { self.x_max } else { x };
    }

    pub fn reset(&mut self, smin: f64, smax: f64) {
        assert!(smax > smin);
        self.b = smin;
        self.m = (Self::NUM_SLOTS - 1) as f64 / (smax - smin);

        let delta_x = 1.0 / self.m;
        let mut cx = smin;
        for slot in self.slots.iter_mut() {
            *slot = DoublePoint2D { x: cx, y: 0.0 };
            cx += delta_x;
        }
        self.n_pts = 0;
        self.x_min = 0.0;
        self.x_max = 0.0;
        self.y_max = 0.0;
    }

    pub fn clear(&mut self) {
        for slot in self.slots.iter_mut() {
            slot.y = 0.0;
        }
        self.n_pts = 0;
        self.x_min = 0.0;
        self.x_max = 0.0;
        self.y_max = 0.0;
    }

    pub fn get_min_x(&self) -> f64 {
        self.x_min
    }

    pub fn get_max_x(&self) -> f64 {
        self.x_max
    }

    pub fn get_max_y(&self) -> f64 {
        self.y_max
    }

    pub fn get_percentile(&self, p: f64) -> f64 {
        assert!(p >= 0.0);
        assert!(p <= 1.0);

        let np = self.n_pts as f64 * p;
        let mut acc_n = 0.0;
        for i in 0..(Self::NUM_SLOTS - 1) {
            if self.slots[i].y > np - acc_n {
                let residual = (np - acc_n) / self.slots[i].y;
                return self.slots[i + 1].x * residual + self.slots[i].x * (1.0 - residual) - 0.5 / self.m;
            }
            acc_n += self.slots[i].y;
        }
        self.b + (Self::NUM_SLOTS - 1) as f64 / (2.0 * self.m)
    }

    pub fn get_slots(&self) -> &[DoublePoint2D] {
        &self.slots
    }
}
