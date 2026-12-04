// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::polar::PolarCoefficients;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PolarPoint {
    pub v: f64,
    pub w: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PolarShape {
    pub points: [PolarPoint; 3],
    pub reference_mass: f64,
}

impl PolarShape {
    pub const fn new(points: [PolarPoint; 3], reference_mass: f64) -> Self {
        Self { points, reference_mass }
    }

    pub fn at(&self, i: usize) -> PolarPoint {
        self.points[i]
    }

    pub fn at_mut(&mut self, i: usize) -> &mut PolarPoint {
        &mut self.points[i]
    }

    pub fn calculate_coefficients(&self) -> PolarCoefficients {
        PolarCoefficients::from_3vw(
            self.points[0].v,
            self.points[1].v,
            self.points[2].v,
            self.points[0].w,
            self.points[1].w,
            self.points[2].w,
        )
    }

    pub fn is_valid(&self) -> bool {
        self.calculate_coefficients().is_valid()
    }
}
