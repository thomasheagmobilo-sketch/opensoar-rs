// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use super::{ThermalBand, ThermalSlice};

#[derive(Clone, Debug)]
pub struct ThermalEncounterCollection {
    pub band: ThermalBand,
}

impl ThermalEncounterCollection {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self {
            band: ThermalBand::new(),
        }
    }

    pub fn reset(&mut self) {
        self.band.reset();
    }

    pub fn merge(&mut self, tb: &ThermalBand) {
        if !tb.valid() {
            return;
        }

        if self.band.empty() {
            self.band = tb.clone();
            self.update_times();
            return;
        }

        self.lower_floor(tb.get_floor());
        self.band.check_expand(tb, false);
        self.merge_unsafe(tb);
        self.update_times();
    }

    pub fn lower_floor(&mut self, new_floor: f64) {
        if self.band.h_min <= new_floor {
            return;
        }

        let delta_move = self.band.h_min - new_floor;

        while self.band.size() as f64 + (delta_move as i32) as f64 / self.band.dh
            > ThermalBand::max_size() as f64
        {
            self.band.decimate(false);
        }

        let index_move = (delta_move / self.band.dh) as u32;
        if index_move != 0 {
            let prev_size = self.band.size();
            self.band.slices.resize(
                (prev_size + index_move) as usize,
                ThermalSlice::new(),
            );
            let mut i = prev_size;
            while i > 0 {
                i -= 1;
                self.band.slices[(i + index_move) as usize] = self.band.slices[i as usize];
            }
            for i in 0..index_move {
                self.band.slices[i as usize].reset();
            }
        }
        self.band.h_min -= index_move as f64 * self.band.dh;
    }

    pub fn merge_unsafe(&mut self, o: &ThermalBand) {
        let range_factor = o.get_spacing() / self.band.get_spacing();
        let num_o = o.size();

        let mut acc = ThermalSlice::new();
        let mut n = 0i32;
        acc.reset();

        for i in 0..num_o {
            let index = self.band.get_slice_index(o.get_slice_height(i));
            let index_end = if i + 1 < num_o {
                self.band.get_slice_index(o.get_slice_height(i + 1))
            } else {
                index + 1
            };

            let slice = *o.get_slice(i);
            acc.merge(&slice);
            n += 1;

            if index_end > index {
                acc.n *= range_factor / n as f64;

                while self.band.size() < index {
                    self.band.slices.push(ThermalSlice::new());
                }

                for j in index..index_end {
                    if j >= self.band.size() {
                        self.band.slices.push(acc);
                    } else {
                        self.band.slices[j as usize].merge(&acc);
                    }
                }

                acc.reset();
                n = 0;
            }
        }
    }

    pub fn update_times(&mut self) {

        let mut t = 0.0;
        self.band.slices[0].time = t;
        for i in 1..self.band.size() {
            t += self.band.slices[(i - 1) as usize].dt;
            self.band.slices[i as usize].time = t;
        }
    }
}

