// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Computer/AverageVarioComputer.cpp/.hpp

use crate::state::{MoreData, VarioInfo};
use basis_core::time::delta_time::DeltaTime;
use math_core::window_filter::WindowFilter;

pub struct AverageVarioComputer {
    delta_time: DeltaTime,
    vario_30s_filter: WindowFilter<30>,
    netto_30s_filter: WindowFilter<30>,
}

impl Default for AverageVarioComputer {
    fn default() -> Self {
        Self::new()
    }
}

impl AverageVarioComputer {
    /// Wie C++: memset(0), dann Konstruktor (DeltaTime beginnt undefiniert).
    pub fn new() -> Self {
        let d = DeltaTime::new();
        Self { delta_time: d, vario_30s_filter: WindowFilter::new(), netto_30s_filter: WindowFilter::new() }
    }

    pub fn reset(&mut self) {
        self.delta_time.reset();
        self.vario_30s_filter.reset();
        self.netto_30s_filter.reset();
    }

    pub fn compute(&mut self, basic: &MoreData, circling: bool, last_circling: bool, vario_info: &mut VarioInfo) {
        let dt = self.delta_time.update(basic.time, 1.0, 0.0);
        if dt < 0.0 || circling != last_circling {
            self.reset();
            vario_info.average = basic.brutto_vario;
            vario_info.netto_average = basic.netto_vario;
            return;
        }

        if dt <= 0.0 {
            return;
        }

        // std::chrono::round<seconds>: auf nächste ganze Sekunde, Hälften zur geraden Zahl
        let elapsed = round_half_even(dt) as u32;
        if elapsed == 0 {
            return;
        }

        for _ in 0..elapsed {
            self.vario_30s_filter.update(basic.brutto_vario);
            self.netto_30s_filter.update(basic.netto_vario);
        }

        vario_info.average = self.vario_30s_filter.average();
        vario_info.netto_average = self.netto_30s_filter.average();
    }
}

/// std::chrono::round: nächste ganze Zahl, bei Gleichstand die gerade.
fn round_half_even(x: f64) -> f64 {
    let lo = x.floor();
    let hi = x.ceil();
    let dl = x - lo;
    let dh = hi - x;
    if dl < dh {
        lo
    } else if dh < dl {
        hi
    } else if lo % 2.0 == 0.0 {
        lo
    } else {
        hi
    }
}
