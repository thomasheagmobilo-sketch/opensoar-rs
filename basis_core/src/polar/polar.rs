// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::polar::{PolarCoefficients, PolarShape};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PolarInfo {
    pub max_ballast: f64,
    pub shape: PolarShape,
    pub wing_area: f64,
    pub v_no: f64,
}

impl PolarInfo {
    pub fn calculate_coefficients(&self) -> PolarCoefficients {
        self.shape.calculate_coefficients()
    }

    pub fn is_valid(&self) -> bool {
        self.shape.is_valid()
    }
}
