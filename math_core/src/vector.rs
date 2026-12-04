// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::angle::Angle;
use crate::fast_rotation::DoublePoint2D;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vector {
    pub point: DoublePoint2D,
}

impl std::ops::Deref for Vector {
    type Target = DoublePoint2D;
    fn deref(&self) -> &DoublePoint2D {
        &self.point
    }
}

impl std::ops::DerefMut for Vector {
    fn deref_mut(&mut self) -> &mut DoublePoint2D {
        &mut self.point
    }
}

impl From<DoublePoint2D> for Vector {
    fn from(point: DoublePoint2D) -> Self {
        Self { point }
    }
}

impl Vector {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { point: DoublePoint2D { x, y } }
    }

    pub fn from_bearing_norm(bearing: Angle, norm: f64) -> Self {
        let (sin_v, cos_v) = bearing.sin_cos();
        Self {
            point: DoublePoint2D {
                x: cos_v * norm,
                y: sin_v * norm,
            },
        }
    }
}
