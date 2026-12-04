// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use basis_core::TimeStamp;
use crate::FloatDuration;
use super::{ThermalBand, ThermalSlice};

#[derive(Clone, Debug)]
pub struct ThermalEncounterBand {
    pub band: ThermalBand,
    pub time_start: TimeStamp,
}

impl ThermalEncounterBand {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        let mut band = Self {
            band: ThermalBand::new(),
            time_start: TimeStamp::undefined(),
        };
        band.reset();
        band
    }

    pub fn reset(&mut self) {
        self.band.reset();
        self.time_start = TimeStamp::undefined();
    }

    pub fn add_sample(&mut self, time: TimeStamp, height: f64) {
        let time_rel: FloatDuration = time - self.time_start;

        if self.band.empty() || height <= self.band.h_min || time_rel <= 0.0 {
            self.start(time, height);
            return;
        }

        let next = self.resize_to_height(height);
        let prev = self.find_penultimate_finished(next, time_rel);
        let tstep = self.estimate_time_step(time_rel, height, prev);

        let mut i = prev + 1;
        while i <= next {
            let t = self.band.slices[(i - 1) as usize].time + tstep;
            self.band.slices[i as usize].set_sample(t);
            self.band.update(i - 1);
            i += 1;
        }

        let p = (height - self.band.get_slice_height(next - 1)) / self.band.dh;
        self.band.slices[next as usize].n = p;
        self.band.update(next);
    }

    pub fn resize_to_height(&mut self, height: f64) -> u32 {
        let mut index = self.band.get_slice_index(height).wrapping_add(1);
        while index.wrapping_add(1) >= ThermalBand::max_size() as u32 {
            self.band.decimate(true);
            index = self.band.get_slice_index(height).wrapping_add(1);
        }

        if self.band.size() > index.wrapping_add(1) {
            self.band
                .slices
                .resize(index.wrapping_add(1) as usize, ThermalSlice::new());
        } else {
            while self.band.size() < index.wrapping_add(1) {
                self.band.slices.push(ThermalSlice::new());
            }
        }
        index
    }

    pub fn find_penultimate_finished(&self, index: u32, time: FloatDuration) -> u32 {
        let mut prev = 0u32;
        while prev + 2 < index
            && self.band.slices[(prev + 2) as usize].n == 1.0
            && self.band.slices[(prev + 1) as usize].time < time
        {
            prev += 1;
        }
        prev
    }

    pub fn estimate_time_step(&self, time: FloatDuration, height: f64, index: u32) -> FloatDuration {
        let dt_comp = time - self.band.slices[index as usize].time;

        let dh_comp = height - self.band.get_slice_height(index);

        dt_comp * (self.band.dh / dh_comp)
    }

    pub fn start(&mut self, time: TimeStamp, height: f64) {
        self.reset();
        self.time_start = time;
        let mut s = ThermalSlice::new();
        s.set_sample(0.0);
        self.band.slices.push(s);
        self.band.h_min = height;
    }
}

