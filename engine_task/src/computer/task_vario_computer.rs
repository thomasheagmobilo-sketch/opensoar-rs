// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use engine_glide::GlideResult;
use math_core::{DiffFilter, Filter};

use crate::stats::TaskVario;

pub struct TaskVarioComputer {
    df: DiffFilter,
    v_lpf: Filter,
}

impl TaskVarioComputer {
    #[allow(clippy::new_without_default)] // API 1:1 zu C++-Konstruktor
    pub fn new() -> Self {
        Self {
            df: DiffFilter::with_default(0.0),
            v_lpf: Filter::with_params(120.0, false),
        }
    }

    pub fn update(&mut self, data: &mut TaskVario, solution: &GlideResult) {
        let v = self.df.update(solution.altitude_difference);
        data.value = self.v_lpf.update(v);
    }

    pub fn reset(&mut self, data: &mut TaskVario, solution: &GlideResult) {
        self.v_lpf.reset(0.0);
        self.df.reset(solution.altitude_difference, 0.0);
        data.reset();
    }
}

