// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

pub const EQUATOR_RADIUS: f64 = 6378137.0;
pub const FLATTENING: f64 = 1.0 / 298.257223563;
pub const POLE_RADIUS: f64 = EQUATOR_RADIUS * (1.0 - FLATTENING);
