// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PolarCoefficients {
    pub a: f64,
    pub b: f64,
    pub c: f64,
}

impl PolarCoefficients {
    pub const fn new(a: f64, b: f64, c: f64) -> Self {
        Self { a, b, c }
    }

    pub const fn invalid() -> Self {
        Self::new(0.0, 0.0, 0.0)
    }

    pub fn set_invalid(&mut self) {
        self.a = 0.0;
        self.b = 0.0;
        self.c = 0.0;
    }

    pub const fn is_valid(&self) -> bool {
        self.a > 0.0 && self.b < 0.0 && self.c > 0.0
    }

    pub fn from_3vw(v1: f64, v2: f64, v3: f64, w1: f64, w2: f64, w3: f64) -> Self {
        let mut result = Self::invalid();
        let mut d = v1 * v1 * (v2 - v3) + v2 * v2 * (v3 - v1) + v3 * v3 * (v1 - v2);
        result.a = if d == 0.0 {
            0.0
        } else {
            -((v2 - v3) * (w1 - w3) + (v3 - v1) * (w2 - w3)) / d
        };
        d = v2 - v3;
        result.b = if d == 0.0 {
            0.0
        } else {
            -(w2 - w3 + result.a * (v2 * v2 - v3 * v3)) / d
        };
        result.c = -(w3 + result.a * v3 * v3 + result.b * v3);
        result
    }

    pub fn from_2vw(v1: f64, v2: f64, w1: f64, w2: f64) -> Self {
        let mut result = Self::invalid();
        let d = (v2 - v1) * (v2 - v1);
        result.a = if d == 0.0 { 0.0 } else { (w2 - w1) / d };
        result.b = -2.0 * result.a * v1;
        result.c = result.a * v1 * v1 + w1;
        result
    }
}
