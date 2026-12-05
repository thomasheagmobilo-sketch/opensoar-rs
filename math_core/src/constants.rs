// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Math/Constants.hpp. Ziel Android/Linux: M_PI, M_PI_2, M_SQRT2, M_SQRT1_2 liefert math.h
// (voller Wert); M_2PI definieren glibc/bionic NICHT -> gekuerzter Wert aus Constants.hpp:22.

// bitgleich zu C++: Literale muessen exakt bleiben (math.h-Werte, gekuerzte Werte)
#![allow(clippy::excessive_precision, clippy::approx_constant)]

pub const M_PI: f64 = 3.14159265358979323846;
pub const M_2PI: f64 = 6.28318530718;
pub const M_PI_2: f64 = 1.57079632679489661923;
pub const M_SQRT2: f64 = 1.41421356237309504880;
pub const M_SQRT1_2: f64 = 0.70710678118654752440;
pub const DEG_TO_RAD: f64 = 0.0174532925199432958;
pub const RAD_TO_DEG: f64 = 57.2957795131;
