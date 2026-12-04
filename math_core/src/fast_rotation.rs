// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::angle::Angle;
use crate::fast_trig::{ifastcosine, ifastsine};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DoublePoint2D {
    pub x: f64,
    pub y: f64,
}

impl DoublePoint2D {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IntPoint2D {
    pub x: i32,
    pub y: i32,
}

impl IntPoint2D {
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

/// Rotate coordinates around the zero origin using double precision.
pub struct FastRotation {
    cost: f64,
    sint: f64,
}

impl FastRotation {
    pub const fn new() -> Self {
        Self { cost: 1.0, sint: 0.0 }
    }

    pub fn from_angle(angle: Angle) -> Self {
        Self {
            cost: angle.fastcosine(),
            sint: angle.fastsine(),
        }
    }

    pub const fn rotate(&self, p: DoublePoint2D) -> DoublePoint2D {
        DoublePoint2D {
            x: p.x * self.cost - p.y * self.sint,
            y: p.y * self.cost + p.x * self.sint,
        }
    }
}

impl Default for FastRotation {
    fn default() -> Self {
        Self::new()
    }
}

/// Same as FastRotation, but works with integer coordinates.
#[derive(Clone, Copy)]
pub struct FastIntegerRotation {
    cost: i32,
    sint: i32,
}

impl FastIntegerRotation {
    pub const SHIFT: i32 = 10;
    pub const ONE: i32 = 1 << Self::SHIFT;
    pub const HALF: i32 = Self::ONE / 2;

    pub const fn new() -> Self {
        Self { cost: Self::ONE, sint: 0 }
    }

    pub fn from_angle(angle: Angle) -> Self {
        Self {
            cost: angle.ifastcosine(),
            sint: angle.ifastsine(),
        }
    }

    pub fn scale(&mut self, multiply: i32, divide: i32) {
        self.cost = self.cost * multiply / divide;
        self.sint = self.sint * multiply / divide;
    }

    pub const fn rotate_raw(&self, p: IntPoint2D) -> IntPoint2D {
        IntPoint2D {
            x: p.x * self.cost - p.y * self.sint,
            y: p.y * self.cost + p.x * self.sint,
        }
    }

    pub const fn rotate(&self, p: IntPoint2D) -> IntPoint2D {
        let raw = self.rotate_raw(p);
        IntPoint2D {
            x: (raw.x + Self::HALF) >> Self::SHIFT,
            y: (raw.y + Self::HALF) >> Self::SHIFT,
        }
    }
}

impl Default for FastIntegerRotation {
    fn default() -> Self {
        Self::new()
    }
}

/// Similar to FastIntegerRotation, but supports scanning one screen row (y is constant).
pub struct FastRowRotation {
    fir: FastIntegerRotation,
    y_cost: i32,
    y_sint: i32,
}

impl FastRowRotation {
    pub const fn new(fir: FastIntegerRotation, y: i32) -> Self {
        let cost = fir.cost;
        let sint = fir.sint;
        Self {
            fir,
            y_cost: y * cost + FastIntegerRotation::HALF,
            y_sint: y * sint - FastIntegerRotation::HALF,
        }
    }

    pub const fn rotate(&self, x: i32) -> IntPoint2D {
        IntPoint2D {
            x: (x * self.fir.cost - self.y_sint + FastIntegerRotation::HALF) >> FastIntegerRotation::SHIFT,
            y: (self.y_cost + x * self.fir.sint + FastIntegerRotation::HALF) >> FastIntegerRotation::SHIFT,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::angle::Angle;

    #[test]
    fn test_fast_rotation() {
        let angle = Angle::radians(0.0);
        let rot = FastRotation::from_angle(angle);
        let p = rot.rotate(DoublePoint2D::new(1.0, 0.0));
        assert!((p.x - 1.0).abs() < 1e-10);
        assert!((p.y - 0.0).abs() < 1e-10);
    }

    #[test]
    fn test_fast_integer_rotation() {
        let angle = Angle::radians(0.0);
        let rot = FastIntegerRotation::from_angle(angle);
        let p = rot.rotate(IntPoint2D::new(1024, 0));
        assert_eq!(p.x, 1024);
        assert_eq!(p.y, 0);
    }

    #[test]
    fn test_fast_row_rotation() {
        let angle = Angle::radians(0.0);
        let fir = FastIntegerRotation::from_angle(angle);
        let row_rot = FastRowRotation::new(fir, 0);
        let p = row_rot.rotate(1024);
        // C++-Original liefert hier (1025, 1) (Rundung/Tabellen), am 30.11. gegen FastRotation.cpp geprueft
        assert_eq!(p.x, 1025);
        assert_eq!(p.y, 1);
    }
}