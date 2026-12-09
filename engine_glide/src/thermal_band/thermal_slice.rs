// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::FloatDuration;

#[derive(Clone, Copy, Debug)]
pub struct ThermalSlice {
    pub w_t: f64,
    pub w_n: f64,
    pub n: f64,
    pub time: FloatDuration,
    pub dt: FloatDuration,
}

impl ThermalSlice {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self {
            w_t: 0.0,
            w_n: 0.0,
            n: 0.0,
            time: 0.0,
            dt: 0.0,
        }
    }

    pub fn set_sample(&mut self, time: FloatDuration) {
        self.time = time;
        self.n = 1.0;
    }

    pub fn merge(&mut self, o: &ThermalSlice) {
        let n_new = self.n + o.n;
        if n_new > 0.0 {
            self.w_n = (self.w_n * self.n + o.w_n * o.n) / n_new;
        } else {
            self.w_n = 0.0;
        }
        self.n = n_new;

        let dt_new = self.dt + o.dt;
        if dt_new > 0.0 {
            self.w_t = (self.w_t * self.dt + o.w_t * o.dt) / dt_new;
        } else {
            self.w_t = 0.0;
        }
        self.dt = dt_new;
    }

    pub fn update(&mut self, o: &ThermalSlice, dh: f64) {
        self.dt = (o.time - self.time) * self.n;
        self.w_t = if self.dt != 0.0 {
            dh * self.n / self.dt
        } else {
            o.w_n
        };
        self.w_n = self.w_t;
        // std::chrono::abs: d >= zero ? d : -d (behaelt -0.0, anders als f64::abs)
        self.dt = if self.dt >= 0.0 { self.dt } else { -self.dt };
    }

    pub fn reset(&mut self) {
        self.w_n = 0.0;
        self.w_t = 0.0;
        self.n = 0.0;
        self.time = 0.0;
        self.dt = 0.0;
    }

    pub fn occupied(&self) -> bool {
        self.n > 0.0
    }
}

