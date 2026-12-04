// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use math_core::Angle;

pub const REARTH: f64 = 6371000.0;

pub fn earth_distance_to_angle(distance: f64) -> Angle {
    Angle::radians(distance / REARTH)
}

pub fn angle_to_earth_distance(angle: Angle) -> f64 {
    angle.radians_value() * REARTH
}
