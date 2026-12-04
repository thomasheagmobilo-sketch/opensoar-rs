// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use math_core::Angle;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpeedVector {
    pub bearing: Angle,
    pub norm: f64,
}

impl SpeedVector {
    pub const fn new(bearing: Angle, norm: f64) -> Self {
        Self { bearing, norm }
    }

    pub fn from_xy(x: f64, y: f64) -> Self {
        let bearing = Angle::from_xy(y, x).as_bearing();
        let norm = x.hypot(y);
        Self { bearing, norm }
    }

    pub const fn zero() -> Self {
        Self { bearing: Angle::zero(), norm: 0.0 }
    }

    pub const fn is_zero(&self) -> bool {
        !self.is_non_zero()
    }

    pub const fn is_non_zero(&self) -> bool {
        self.norm > 0.0
    }

    pub fn reciprocal(&self) -> Self {
        Self { bearing: self.bearing.reciprocal(), norm: self.norm }
    }
}

/// Math/Vector.hpp:21 `Vector(const SpeedVector speed)`: x = cos(bearing)*norm, y = sin(bearing)*norm.
/// (Liegt in geo_core, weil SpeedVector hier definiert ist und geo_core von math_core abhaengt.)
impl From<SpeedVector> for math_core::Vector {
    fn from(speed: SpeedVector) -> Self {
        let (s, c) = speed.bearing.sin_cos();
        math_core::Vector::new(c * speed.norm, s * speed.norm)
    }
}
