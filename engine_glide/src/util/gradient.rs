// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

#[allow(clippy::manual_clamp)] // bitgleich zu C++: NaN/-0.0 wie std::min/max
pub fn angle_to_gradient(d: f64) -> f64 {
    if d != 0.0 {
        let value = 1.0 / d;
        if value < -999.0 {
            -999.0
        } else if value > 999.0 {
            999.0
        } else {
            value
        }
    } else {
        999.0
    }
}

pub fn gradient_valid(d: f64) -> bool {
    d.abs() < 999.0
}
