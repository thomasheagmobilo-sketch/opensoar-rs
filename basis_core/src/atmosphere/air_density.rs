// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

const ISA_SEA_LEVEL_DENSITY: f64 = 1.225;
const K4: f64 = 44330.8;
const K6: f64 = 1.0 / 42266.5;
const K7: f64 = 1.0 / 0.234969;

pub fn air_density(altitude: f64) -> f64 {
    ((K4 - altitude) * K6).powf(K7)
}

pub fn air_density_ratio(altitude: f64) -> f64 {
    (ISA_SEA_LEVEL_DENSITY / air_density(altitude)).sqrt()
}
