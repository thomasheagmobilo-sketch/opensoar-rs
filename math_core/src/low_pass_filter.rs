// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

pub const fn low_pass_filter(y_last: f64, x_in: f64, fact: f64) -> f64 {
    (1.0 - fact) * y_last + fact * x_in
}
