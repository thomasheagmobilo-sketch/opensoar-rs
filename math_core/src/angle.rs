// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use std::ops::{Add, AddAssign, Div, Mul, MulAssign, Neg, Sub, SubAssign};
use crate::fast_trig::{fastsine, fastcosine, invfastcosine, ifastsine, ifastcosine};

#[allow(unused_imports)]
use crate::constants::{M_PI, M_2PI, M_PI_2, DEG_TO_RAD, RAD_TO_DEG};

/// w31: zieht von `y > 0` in ganzen Zweierpotenz-Bereichen `2*pi` ab, bitgleich zur Einzelschrittschleife des
/// Originals, solange `y` gross ist (kaputte Dateien liefern Werte, bei denen das Original Minuten bis endlos
/// rechnet). Innerhalb eines Bereichs ist die gerundete Schrittweite ab dem zweiten Schritt konstant, der Sprung
/// also exakt. Rest (unter 1000) erledigt die Schleife des Aufrufers.
fn grob_reduzieren(mut y: f64) -> f64 {
    while y > 1000.0 {
        let y1 = y - M_2PI;
        let y2 = y1 - M_2PI;
        if y2 == y1 {
            // Abweichung vom Original (w31): ab etwa 2^55 aendert das Abziehen nichts mehr, dort haengt es.
            return y % M_2PI;
        }
        y = y2;
        let bereich = y2.to_bits() >> 52;
        if y1.to_bits() >> 52 == bereich {
            let schritt = y1 - y2;
            let untergrenze = f64::from_bits(bereich << 52);
            let n = ((y2 - untergrenze) / schritt).floor() - 1.0;
            if n > 0.0 {
                y -= n * schritt;
            }
        }
    }
    y
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DMS {
    pub degrees: u32,
    pub minutes: u32,
    pub seconds: u32,
    pub negative: bool,
}

impl DMS {
    pub const fn new(degrees: u32, minutes: u32, seconds: u32, negative: bool) -> Self {
        Self { degrees, minutes, seconds, negative }
    }

    pub const fn to_absolute_float(&self) -> f64 {
        self.degrees as f64 + self.minutes as f64 / 60.0 + self.seconds as f64 / 3600.0
    }

    pub const fn to_float(&self) -> f64 {
        if self.negative {
            -self.to_absolute_float()
        } else {
            self.to_absolute_float()
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DMM {
    pub degrees: u32,
    pub minutes: u32,
    pub decimal_minutes: u32,
    pub positive: bool,
}

#[derive(Clone, Copy, PartialEq, PartialOrd, Debug)]
pub struct Angle(f64);

impl Angle {
    pub const fn zero() -> Self {
        Self(0.0)
    }

    pub const fn native(value: f64) -> Self {
        Self(value)
    }

    pub const fn full_circle() -> Self {
        Self(M_2PI)
    }

    pub const fn half_circle() -> Self {
        Self(M_PI)
    }

    pub const fn quarter_circle() -> Self {
        Self(M_PI_2)
    }

    pub const fn native_value(&self) -> f64 {
        self.0
    }

    pub const fn degrees(value: f64) -> Self {
        Self(value * DEG_TO_RAD)
    }

    pub const fn radians(value: f64) -> Self {
        Self(value)
    }

    pub const fn degrees_value(&self) -> f64 {
        self.0 * RAD_TO_DEG
    }

    pub const fn radians_value(&self) -> f64 {
        self.0
    }

    pub const fn hours(&self) -> f64 {
        self.0 * 24.0 / M_2PI
    }

    pub const fn from_dms(degrees: u32, minutes: u32, seconds: u32, negative: bool) -> Self {
        Self::degrees(DMS::new(degrees, minutes, seconds, negative).to_float())
    }

    pub fn to_dms(&self) -> DMS {
        let negative = self.0 < 0.0;
        let abs_degrees = self.absolute_degrees();
        let total_seconds = (abs_degrees * 3600.0).round() as u64;

        let seconds = (total_seconds % 60) as u32;
        let total_minutes = total_seconds / 60;
        let minutes = (total_minutes % 60) as u32;
        let degrees = (total_minutes / 60) as u32;

        DMS::new(degrees, minutes, seconds, negative)
    }

    pub fn to_dmm(&self) -> DMM {
        let positive = self.0 >= 0.0;
        let abs_degrees = self.absolute_degrees();
        // Original: `unsigned value = lround(...)` schneidet auf 32 Bit ab (w8d, CaiLNav-Differenztest)
        let total_milli_minutes = ((abs_degrees * 60000.0).round() as i64 as u32) as u64;

        let degrees = (total_milli_minutes / 60000) as u32;
        let remainder = total_milli_minutes % 60000;
        let minutes = (remainder / 1000) as u32;
        let decimal_minutes = (remainder % 1000) as u32;

        DMM { degrees, minutes, decimal_minutes, positive }
    }

    pub const fn absolute(&self) -> Self {
        Self(self.0.abs())
    }

    #[inline]
    pub fn tan(&self) -> f64 {
        self.0.tan()
    }

    pub fn sin(&self) -> f64 {
        self.0.sin()
    }

    pub fn accurate_half_sin(&self) -> f64 {
        self.half().sin()
    }

    pub fn cos(&self) -> f64 {
        self.0.cos()
    }

    pub fn fastsine(&self) -> f64 {
        fastsine(self.0)
    }

    pub fn fastcosine(&self) -> f64 {
        fastcosine(self.0)
    }

    pub fn invfastcosine(&self) -> f64 {
        invfastcosine(self.0)
    }

    pub fn ifastsine(&self) -> i32 {
        ifastsine(self.0)
    }

    pub fn ifastcosine(&self) -> i32 {
        ifastcosine(self.0)
    }

    pub const fn is_positive(&self) -> bool {
        self.0 > 0.0
    }

    pub const fn is_negative(&self) -> bool {
        self.0.is_sign_negative()
    }

    pub fn sin_cos(&self) -> (f64, f64) {
        self.0.sin_cos()
    }

    pub fn absolute_degrees(&self) -> f64 {
        self.absolute().degrees_value()
    }

    pub fn absolute_radians(&self) -> f64 {
        self.absolute().radians_value()
    }

    pub fn flip(&mut self) {
        self.0 = -self.0;
    }

    pub const fn flipped(&self) -> Self {
        Self(-self.0)
    }

    #[inline]
    pub fn as_bearing(&self) -> Self {
        // Angle.cpp: Release-Zweig (assert aus): nur !isnormal -> Zero(), kein Betragsgrenzwert
        if !self.0.is_normal() {
            return Self::zero();
        }

        let mut retval = self.0;
        retval = grob_reduzieren(retval.abs()).copysign(retval);
        while retval < 0.0 {
            retval += M_2PI;
        }
        while retval >= M_2PI {
            retval -= M_2PI;
        }
        Self(retval)
    }

    #[inline]
    pub fn as_delta(&self) -> Self {
        // Angle.cpp: Release-Zweig (assert aus): nur !isnormal -> Zero(), kein Betragsgrenzwert
        if !self.0.is_normal() {
            return Self::zero();
        }

        let mut retval = self.0;
        retval = grob_reduzieren(retval.abs()).copysign(retval);
        while retval <= -M_PI {
            retval += M_2PI;
        }
        while retval > M_PI {
            retval -= M_2PI;
        }
        Self(retval)
    }

    pub const fn half(&self) -> Self {
        Self(self.0 * 0.5)
    }

    #[inline]
    pub fn reciprocal(&self) -> Self {
        (*self + Self::half_circle()).as_bearing()
    }

    pub fn half_angle(&self, end: Self) -> Self {
        if self.0 == end.0 {
            self.reciprocal()
        } else if self.0 > end.0 {
            if (*self - end) < Self::half_circle() {
                (*self + end).half().reciprocal()
            } else {
                (*self + end).half()
            }
        } else {
            if (end - *self) < Self::half_circle() {
                (*self + end).half().reciprocal()
            } else {
                (*self + end).half()
            }
        }
    }

    pub fn fraction(&self, end: Self, fraction: f64) -> Self {
        if self.0 == end.0 {
            return *self;
        }
        let diff = (end - *self).as_delta();
        Self(self.0 + diff.0 * fraction)
    }

    /// Angle.hpp:338 `fdim`: positive difference (std::fdim auf dem Rohwert).
    pub fn fdim(&self, x: Self) -> Self {
        let (a, b) = (self.0, x.0);
        if a.is_nan() || b.is_nan() {
            return Self(f64::NAN);
        }
        Self(if a > b { a - b } else { 0.0 })
    }

    #[inline]
    pub fn between(&self, start: Self, end: Self) -> bool {
        let width = (end - start).as_bearing();
        let delta = (*self - start).as_bearing();
        delta <= width
    }

    pub fn compare_roughly(&self, other: Self, threshold: Self) -> bool {
        let delta = (*self - other).as_delta();
        delta >= -threshold && delta <= threshold
    }

    #[inline]
    pub fn asin(x: f64) -> Self {
        Self(x.asin())
    }

    #[inline]
    pub fn acos(x: f64) -> Self {
        Self(x.acos())
    }

    #[inline]
    pub fn from_xy(x: f64, y: f64) -> Self {
        Self(y.atan2(x))
    }
}

impl Add for Angle {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self(self.0 + other.0)
    }
}

impl AddAssign for Angle {
    fn add_assign(&mut self, other: Self) {
        self.0 += other.0;
    }
}

impl Sub for Angle {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Self(self.0 - other.0)
    }
}

impl SubAssign for Angle {
    fn sub_assign(&mut self, other: Self) {
        self.0 -= other.0;
    }
}

impl Neg for Angle {
    type Output = Self;
    fn neg(self) -> Self {
        Self(-self.0)
    }
}

impl Mul<f64> for Angle {
    type Output = Self;
    fn mul(self, x: f64) -> Self {
        Self(self.0 * x)
    }
}

impl MulAssign<f64> for Angle {
    fn mul_assign(&mut self, x: f64) {
        self.0 *= x;
    }
}

impl Div<f64> for Angle {
    type Output = Self;
    fn div(self, x: f64) -> Self {
        Self(self.0 / x)
    }
}

impl Div<Angle> for Angle {
    type Output = f64;
    fn div(self, other: Angle) -> f64 {
        self.0 / other.0
    }
}

/// Angle.hpp:109 `Angle(DMS dms) : Angle(Degrees(dms.ToFloat()))`.
impl From<DMS> for Angle {
    fn from(dms: DMS) -> Self {
        Angle::degrees(dms.to_float())
    }
}
