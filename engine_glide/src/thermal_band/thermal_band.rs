// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::FloatDuration;
use super::ThermalSlice;

const NUM_SLICES: u32 = 64;
const MIN_VALID_TIME: FloatDuration = 30.0;

#[derive(Clone, Debug)]
pub struct ThermalBand {
    pub h_min: f64,
    pub dh: f64,
    pub slices: Vec<ThermalSlice>,
}

impl ThermalBand {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        let mut band = Self {
            h_min: 0.0,
            dh: 0.0,
            slices: Vec::with_capacity(NUM_SLICES as usize),
        };
        band.reset();
        band
    }

    pub fn get_floor(&self) -> f64 {
        self.h_min
    }

    pub fn get_ceiling(&self) -> f64 {
        self.get_slice_height(self.size())
    }

    pub fn get_slice_center(&self, index: u32) -> f64 {
        if index.wrapping_add(1) == self.size() {
            self.get_slice_height(index.saturating_sub(1))
                + self.slices[index as usize].n * self.dh
                + self.dh / 2.0
        } else {
            self.get_slice_height(index) + self.dh / 2.0
        }
    }

    pub fn get_slice_height(&self, index: u32) -> f64 {
        self.h_min + index as f64 * self.dh
    }

    pub fn get_spacing(&self) -> f64 {
        self.dh
    }

    pub fn valid(&self) -> bool {
        let size = self.size();
        size > 1 && self.slices[(size - 1) as usize].time > MIN_VALID_TIME
    }

    pub fn reset(&mut self) {
        self.dh = 10.0;
        self.h_min = 0.0;
        self.slices.clear();
    }

    pub const fn max_size() -> usize {
        NUM_SLICES as usize
    }

    pub fn size(&self) -> u32 {
        self.slices.len() as u32
    }

    pub fn empty(&self) -> bool {
        self.slices.is_empty()
    }

    pub fn get_max_n(&self) -> f64 {
        let mut n = 0.0;
        for slice in &self.slices {
            if slice.n > n {
                n = slice.n;
            }
        }
        n
    }

    pub fn get_time_elapsed(&self) -> FloatDuration {
        let mut t: FloatDuration = 0.0;
        let mut i = 0u32;
        while i + 1 < self.size() {
            t += self.slices[i as usize].dt;
            i += 1;
        }
        t
    }

    pub fn get_max_w(&self) -> f64 {
        let mut w = 0.0;
        let mut i = 0u32;
        while i + 1 < self.size() {
            if self.slices[i as usize].w_n > w {
                w = self.slices[i as usize].w_n;
            }
            i += 1;
        }
        w
    }

    pub fn get_slice(&self, index: u32) -> &ThermalSlice {
        &self.slices[index as usize]
    }

    pub fn occupied(&self, index: u32) -> bool {
        if index >= self.size() {
            return false;
        }
        self.slices[index as usize].occupied()
    }

    pub fn get_slice_index(&self, height: f64) -> u32 {
        ((height - self.h_min) / self.dh) as u32
    }

    pub fn update(&mut self, index: u32) {
        if index + 1 < self.size() {
            let next = self.slices[(index + 1) as usize];
            let dh = self.dh;
            self.slices[index as usize].update(&next, dh);
        } else if index != 0 {
            let prev = self.slices[(index - 1) as usize];
            let dh = self.dh;
            self.slices[index as usize].update(&prev, -dh);
        }
    }

    #[allow(clippy::manual_div_ceil)] // bitgleich zu C++: Ganzzahlausdruck wie Original
    pub fn decimate(&mut self, update: bool) {

        self.dh *= 2.0;
        let new_size = (self.size() + 1) / 2;
        for i in 0..new_size {
            let mut s = self.slices[(i * 2) as usize];
            if i * 2 + 1 < self.size() {
                let o = self.slices[(i * 2 + 1) as usize];
                s.merge(&o);
            }
            self.slices[i as usize] = s;
        }
        self.slices.resize(new_size as usize, ThermalSlice::new());

        for i in 0..self.size() {
            self.slices[i as usize].n /= 2.0;
            if update {
                self.update(i);
            }
        }
    }

    pub fn check_expand(&mut self, tb: &ThermalBand, update: bool) {

        while self.get_slice_index(tb.get_ceiling()).wrapping_add(1) >= NUM_SLICES {
            self.decimate(update);
        }
    }
}

