// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Math/Trig.hpp: sin_cos(). Android (__clang__) und MSVC: getrennt sin()/cos();
// Apple benutzt __sincos, Linux/gcc sincos (Zusatzplattformen, 1 ULP moeglich).

#[inline]
pub fn sin_cos(theta: f64) -> (f64, f64) {
    (theta.sin(), theta.cos())
}
