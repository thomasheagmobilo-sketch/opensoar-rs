// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

pub fn iround(x: f64) -> i32 {
    x.round() as i32
}

pub fn uround(x: f64) -> u32 {
    (x + 0.5) as u32
}

pub fn square<T: std::ops::Mul<Output = T> + Copy>(a: T) -> T {
    a * a
}

pub fn cubic<T: std::ops::Mul<Output = T> + Copy>(a: T) -> T {
    a * a * a
}

pub fn cathetus(hypotenuse: f64, cathetus1: f64) -> f64 {
    (square(hypotenuse) - square(cathetus1)).sqrt()
}

pub fn space_diagonal(a: f64, b: f64, c: f64) -> f64 {
    (square(a) + square(b) + square(c)).sqrt()
}

pub fn sigmoid(x: f64) -> f64 {
    2.0 / (1.0 + (-x).exp()) - 1.0
}
