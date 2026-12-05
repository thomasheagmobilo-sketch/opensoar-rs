// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::angle::Angle;
use crate::util::square;

pub struct Filter {
    a: [f64; 3],
    b: [f64; 2],
    x: [f64; 3],
    y: [f64; 2],
    #[cfg(debug_assertions)]
    ok: bool,
}

impl Filter {
    #[allow(clippy::new_without_default)] // API 1:1 zu C++-Konstruktor
    pub fn new() -> Self {
        Self {
            a: [0.0; 3],
            b: [0.0; 2],
            x: [0.0; 3],
            y: [0.0; 2],
            #[cfg(debug_assertions)]
            ok: false,
        }
    }

    pub fn with_params(cutoff_wavelength: f64, bessel: bool) -> Self {
        let mut f = Self::new();
        f.design(cutoff_wavelength, bessel);
        f
    }

    pub fn design(&mut self, cutoff_wavelength: f64, bessel: bool) -> bool {
        let sample_freq = 1.0;
        let n = 1.0;
        let c;
        let g;
        let p;

        if bessel {
            c = (((2.0f64.powf(1.0 / n) - 0.75).sqrt() - 0.5).powf(-0.5)) / 3.0f64.sqrt();
            g = 3.0;
            p = 3.0;
        } else {
            c = (2.0f64.powf(0.5 / n) - 1.0).powf(-0.5);
            g = 1.0;
            p = 2.0;
        }

        let f_star = c / (sample_freq * cutoff_wavelength);

        if f_star <= 0.0 || f_star >= 1.0 / 8.0 {
            #[cfg(debug_assertions)]
            {
                self.ok = false;
            }
            return false;
        }

        let omega0 = (Angle::half_circle() * f_star).tan();
        let k1 = p * omega0;
        let k2 = g * square(omega0);

        self.a[0] = k2 / (1.0 + k1 + k2);
        self.a[1] = 2.0 * self.a[0];
        self.a[2] = self.a[0];
        self.b[0] = self.a[1] * (1.0 / k2 - 1.0);
        self.b[1] = 1.0 - (self.a[0] + self.a[1] + self.a[2] + self.b[0]);

        self.reset(0.0);

        #[cfg(debug_assertions)]
        {
            self.ok = true;
        }
        true
    }

    pub fn reset(&mut self, x0: f64) -> f64 {
        self.x[0] = x0;
        self.y[0] = x0;
        self.x[1] = x0;
        self.y[1] = x0;
        self.x[2] = x0;
        x0
    }

    pub fn update(&mut self, x0: f64) -> f64 {
        #[cfg(debug_assertions)]
        assert!(self.ok);

        self.x[2] = self.x[1];
        self.x[1] = self.x[0];
        self.x[0] = x0;

        let _y = self.a[0] * self.x[0]
            + self.a[1] * self.x[1]
            + self.a[2] * self.x[2]
            + self.b[0] * self.y[0]
            + self.b[1] * self.y[1];

        self.y[1] = self.y[0];
        self.y[0] = _y;

        _y
    }
}
