// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::fast_rotation::{DoublePoint2D, IntPoint2D};
use std::ops::{Add, AddAssign, Div, Mul, Neg, Sub, SubAssign};

pub fn dot_product(a: DoublePoint2D, b: DoublePoint2D) -> f64 {
    a.x * b.x + a.y * b.y
}

pub fn cross_product(a: DoublePoint2D, b: DoublePoint2D) -> f64 {
    a.x * b.y - b.x * a.y
}

pub fn manhattan_distance(a: DoublePoint2D, b: DoublePoint2D) -> f64 {
    (a.x - b.x).abs() + (a.y - b.y).abs()
}

// ---------------------------------------------------------------------------
// Point2D.hpp: Methoden und Operatoren (Area, MagnitudeSquared, Magnitude,
// +, -, unaeres -, +=, -=, *, /, DotProduct, CrossProduct, ManhattanDistance)
// fuer alle Instanzen: IntPoint2D, DoublePoint2D, FloatPoint2D, UnsignedPoint2D.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FloatPoint2D {
    pub x: f32,
    pub y: f32,
}

impl FloatPoint2D {
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UnsignedPoint2D {
    pub x: u32,
    pub y: u32,
}

impl UnsignedPoint2D {
    pub const fn new(x: u32, y: u32) -> Self {
        Self { x, y }
    }
}

macro_rules! point2d_common {
    ($P:ident, $T:ty) => {
        impl Add for $P {
            type Output = $P;
            fn add(self, o: $P) -> $P {
                point2d_common!(@add self, o, $P, $T)
            }
        }
        impl Sub for $P {
            type Output = $P;
            fn sub(self, o: $P) -> $P {
                point2d_common!(@sub self, o, $P, $T)
            }
        }
        impl AddAssign for $P {
            fn add_assign(&mut self, o: $P) {
                *self = *self + o;
            }
        }
        impl SubAssign for $P {
            fn sub_assign(&mut self, o: $P) {
                *self = *self - o;
            }
        }
    };
    (@add $a:ident, $o:ident, $P:ident, $T:ty) => { $P { x: $a.x + $o.x, y: $a.y + $o.y } };
    (@sub $a:ident, $o:ident, $P:ident, $T:ty) => { $P { x: $a.x - $o.x, y: $a.y - $o.y } };
}

point2d_common!(DoublePoint2D, f64);
point2d_common!(FloatPoint2D, f32);

// Ganzzahl-Typen: wrapping (in C++ ist Ueberlauf bei int UB, bei unsigned Modulo).
macro_rules! point2d_int {
    ($P:ident, $T:ty) => {
        impl Add for $P {
            type Output = $P;
            fn add(self, o: $P) -> $P {
                $P { x: self.x.wrapping_add(o.x), y: self.y.wrapping_add(o.y) }
            }
        }
        impl Sub for $P {
            type Output = $P;
            fn sub(self, o: $P) -> $P {
                $P { x: self.x.wrapping_sub(o.x), y: self.y.wrapping_sub(o.y) }
            }
        }
        impl AddAssign for $P {
            fn add_assign(&mut self, o: $P) {
                *self = *self + o;
            }
        }
        impl SubAssign for $P {
            fn sub_assign(&mut self, o: $P) {
                *self = *self - o;
            }
        }
        impl Mul<$T> for $P {
            type Output = $P;
            fn mul(self, z: $T) -> $P {
                $P { x: self.x.wrapping_mul(z), y: self.y.wrapping_mul(z) }
            }
        }
        impl Div<$T> for $P {
            type Output = $P;
            fn div(self, z: $T) -> $P {
                $P { x: self.x / z, y: self.y / z }
            }
        }
        // Z = double: a.x * z wird in double gerechnet und auf den Skalar abgeschnitten
        impl Mul<f64> for $P {
            type Output = $P;
            fn mul(self, z: f64) -> $P {
                $P { x: (self.x as f64 * z) as $T, y: (self.y as f64 * z) as $T }
            }
        }
        impl Div<f64> for $P {
            type Output = $P;
            fn div(self, z: f64) -> $P {
                $P { x: (self.x as f64 / z) as $T, y: (self.y as f64 / z) as $T }
            }
        }
        impl $P {
            /// Point2D::Area (product_type = Skalartyp)
            pub fn area(&self) -> $T {
                self.x.wrapping_mul(self.y)
            }
            /// Point2D::MagnitudeSquared
            pub fn magnitude_squared(&self) -> $T {
                self.x.wrapping_mul(self.x).wrapping_add(self.y.wrapping_mul(self.y))
            }
            /// Point2D::Magnitude = std::hypot(x, y) (nach double befoerdert)
            pub fn magnitude(&self) -> f64 {
                (self.x as f64).hypot(self.y as f64)
            }
            /// DotProduct (RT = product_type)
            pub fn dot_product(self, b: $P) -> $T {
                self.x.wrapping_mul(b.x).wrapping_add(self.y.wrapping_mul(b.y))
            }
            /// CrossProduct (RT = product_type)
            pub fn cross_product(self, b: $P) -> $T {
                self.x.wrapping_mul(b.y).wrapping_sub(b.x.wrapping_mul(self.y))
            }
            /// ManhattanDistance (RT = scalar_type, AbsoluteDifference ohne abs())
            pub fn manhattan_distance(self, b: $P) -> $T {
                let ad = |a: $T, b: $T| -> $T { if a < b { b.wrapping_sub(a) } else { a.wrapping_sub(b) } };
                ad(self.x, b.x).wrapping_add(ad(self.y, b.y))
            }
        }
    };
}

point2d_int!(IntPoint2D, i32);
point2d_int!(UnsignedPoint2D, u32);

impl Neg for IntPoint2D {
    type Output = IntPoint2D;
    fn neg(self) -> IntPoint2D {
        IntPoint2D { x: self.x.wrapping_neg(), y: self.y.wrapping_neg() }
    }
}

impl Neg for DoublePoint2D {
    type Output = DoublePoint2D;
    fn neg(self) -> DoublePoint2D {
        DoublePoint2D { x: -self.x, y: -self.y }
    }
}

impl Neg for FloatPoint2D {
    type Output = FloatPoint2D;
    fn neg(self) -> FloatPoint2D {
        FloatPoint2D { x: -self.x, y: -self.y }
    }
}

impl Mul<f64> for DoublePoint2D {
    type Output = DoublePoint2D;
    fn mul(self, z: f64) -> DoublePoint2D {
        DoublePoint2D { x: self.x * z, y: self.y * z }
    }
}

impl Div<f64> for DoublePoint2D {
    type Output = DoublePoint2D;
    fn div(self, z: f64) -> DoublePoint2D {
        DoublePoint2D { x: self.x / z, y: self.y / z }
    }
}

impl DoublePoint2D {
    pub fn area(&self) -> f64 {
        self.x * self.y
    }
    pub fn magnitude_squared(&self) -> f64 {
        self.x * self.x + self.y * self.y
    }
    pub fn magnitude(&self) -> f64 {
        self.x.hypot(self.y)
    }
    pub fn dot_product(self, b: DoublePoint2D) -> f64 {
        dot_product(self, b)
    }
    pub fn cross_product(self, b: DoublePoint2D) -> f64 {
        cross_product(self, b)
    }
    pub fn manhattan_distance(self, b: DoublePoint2D) -> f64 {
        let ad = |a: f64, b: f64| -> f64 { if a < b { b - a } else { a - b } };
        ad(self.x, b.x) + ad(self.y, b.y)
    }
}

// float: a.x * z mit Z = float rechnet in float, mit Z = double in double (dann auf float gekuerzt)
impl Mul<f32> for FloatPoint2D {
    type Output = FloatPoint2D;
    fn mul(self, z: f32) -> FloatPoint2D {
        FloatPoint2D { x: self.x * z, y: self.y * z }
    }
}
impl Div<f32> for FloatPoint2D {
    type Output = FloatPoint2D;
    fn div(self, z: f32) -> FloatPoint2D {
        FloatPoint2D { x: self.x / z, y: self.y / z }
    }
}
impl Mul<f64> for FloatPoint2D {
    type Output = FloatPoint2D;
    fn mul(self, z: f64) -> FloatPoint2D {
        FloatPoint2D { x: (self.x as f64 * z) as f32, y: (self.y as f64 * z) as f32 }
    }
}
impl Div<f64> for FloatPoint2D {
    type Output = FloatPoint2D;
    fn div(self, z: f64) -> FloatPoint2D {
        FloatPoint2D { x: (self.x as f64 / z) as f32, y: (self.y as f64 / z) as f32 }
    }
}

impl FloatPoint2D {
    pub fn area(&self) -> f32 {
        self.x * self.y
    }
    pub fn magnitude_squared(&self) -> f32 {
        self.x * self.x + self.y * self.y
    }
    /// std::hypot(float, float) -> hypotf, Rueckgabe double (Point2D::Magnitude)
    pub fn magnitude(&self) -> f64 {
        self.x.hypot(self.y) as f64
    }
    pub fn dot_product(self, b: FloatPoint2D) -> f32 {
        self.x * b.x + self.y * b.y
    }
    pub fn cross_product(self, b: FloatPoint2D) -> f32 {
        self.x * b.y - b.x * self.y
    }
    pub fn manhattan_distance(self, b: FloatPoint2D) -> f32 {
        let ad = |a: f32, b: f32| -> f32 { if a < b { b - a } else { a - b } };
        ad(self.x, b.x) + ad(self.y, b.y)
    }
}
