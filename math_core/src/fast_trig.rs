// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

// bitgleich zu C++: generierte Tabellen (build.rs, MathTables.h) und gekuerzte Konstanten duerfen nicht umgeschrieben werden
#![allow(clippy::excessive_precision, clippy::large_const_arrays, clippy::approx_constant)]

include!(concat!(env!("OUT_DIR"), "/tables.rs"));

pub const INT_ANGLE_RANGE: usize = 4096;
pub const INT_ANGLE_MASK: usize = INT_ANGLE_RANGE - 1;
pub const INT_QUARTER_CIRCLE: usize = INT_ANGLE_RANGE / 4;
// wie FastTrig.hpp: INT_ANGLE_RANGE / M_2PI (gekuerzter Wert 6.28318530718, s. angle.rs)
pub const INT_ANGLE_MULT: f64 = INT_ANGLE_RANGE as f64 / 6.28318530718;

#[inline]
pub const fn normalize_int_angle(angle: usize) -> usize {
    angle & INT_ANGLE_MASK
}

#[inline]
pub const fn int_angle_for_cos(angle: usize) -> usize {
    normalize_int_angle(angle + INT_QUARTER_CIRCLE)
}

#[inline]
pub fn unsafe_radians_to_int_angle(radians: f64) -> usize {
    // Add INT_ANGLE_RANGE * 10 to ensure positive, then add 0.5 for rounding
    (radians * INT_ANGLE_MULT + (10.0 * INT_ANGLE_RANGE as f64 + 0.5)) as usize
}

#[inline]
pub fn native_to_int(x: f64) -> usize {
    normalize_int_angle(unsafe_radians_to_int_angle(x))
}

#[inline]
pub fn native_to_int_cos(x: f64) -> usize {
    int_angle_for_cos(unsafe_radians_to_int_angle(x))
}

#[inline]
pub fn fastsine(x: f64) -> f64 {
    SINETABLE[native_to_int(x)]
}

#[inline]
pub fn fastcosine(x: f64) -> f64 {
    SINETABLE[native_to_int_cos(x)]
}

#[inline]
pub fn invfastcosine(x: f64) -> f64 {
    INVCOSINETABLE[native_to_int(x)]
}

#[inline]
pub fn ifastsine(x: f64) -> i32 {
    ISINETABLE[native_to_int(x)] as i32
}

#[inline]
pub fn ifastcosine(x: f64) -> i32 {
    ISINETABLE[native_to_int_cos(x)] as i32
}

/// FastTrig.hpp `IntAngleToRadians`.
#[inline]
pub fn int_angle_to_radians(angle: usize) -> f64 {
    angle as f64 / INT_ANGLE_MULT
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fastsine_cosine() {
        // Test some known values
        assert!((fastsine(0.0) - 0.0).abs() < 1e-10);
        assert!((fastcosine(0.0) - 1.0).abs() < 1e-6);
    }
}
