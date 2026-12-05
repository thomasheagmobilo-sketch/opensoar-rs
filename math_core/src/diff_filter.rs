// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

pub struct DiffFilter {
    x: [f64; 7],
}

impl DiffFilter {
    #[allow(clippy::new_without_default)] // API 1:1 zu C++-Konstruktor
    pub fn new() -> Self {
        Self { x: [0.0; 7] }
    }

    pub fn with_default(x_default: f64) -> Self {
        let mut df = Self::new();
        df.reset(x_default, 0.0);
        df
    }

    pub fn reset(&mut self, x0: f64, y0: f64) {
        for i in 0..7 {
            self.x[i] = x0 - y0 * (i as f64);
        }
    }

    pub fn update(&mut self, x0: f64) -> f64 {
        for i in (1..7).rev() {
            self.x[i] = self.x[i - 1];
        }
        self.x[0] = x0;

        const M_PI_2: f64 = std::f64::consts::FRAC_PI_2;
        ((self.x[6] - self.x[0]) / 16.0 + self.x[2] - self.x[4]) / M_PI_2
    }
}
