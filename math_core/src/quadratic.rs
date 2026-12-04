// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

pub struct Quadratic {
    da: f64,
    b: f64,
    denom: f64,
}

impl Quadratic {
    pub const fn new_b_c(b: f64, c: f64) -> Self {
        Self {
            da: 2.0,
            b,
            denom: b * b - 4.0 * c,
        }
    }

    pub const fn new_a_b_c(a: f64, b: f64, c: f64) -> Self {
        let da = 2.0 * a;
        Self {
            da,
            b,
            denom: b * b - 4.0 * a * c,
        }
    }

    pub const fn check(&self) -> bool {
        if self.denom < 0.0 {
            return false;
        }
        if self.da == 0.0 {
            return false;
        }
        true
    }

    pub fn solution_max(&self) -> f64 {
        assert!(self.check());
        self.solution(self.da > 0.0)
    }

    pub fn solution_min(&self) -> f64 {
        assert!(self.check());
        self.solution(self.da <= 0.0)
    }

    /// Quadratic.hpp:88 `Solution(positive)` (public).
    pub fn solution(&self, positive: bool) -> f64 {
        assert!(self.check());
        let sqrt_denom = self.denom.sqrt();
        (-self.b + if positive { sqrt_denom } else { -sqrt_denom }) / self.da
    }
}
