// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! TeamCode/TeamCode.cpp: fünfstelliger Teamcode (zwei Stellen Peilung, drei Stellen Abstand, Basis 36).

use geo_core::{GeoPoint, find_latitude_longitude};
use math_core::{Angle, uround};

const BASE: u32 = 36;
const TEAMCODE_COMBINATIONS: u32 = BASE * BASE;
/// StaticString<10>
const CAPACITY: usize = 10;

fn angle_factor() -> Angle {
    Angle::full_circle() / TEAMCODE_COMBINATIONS as f64
}

/// Dekodiert den Teamcode (oder einen Teil davon) ab `start`, höchstens `length` Zeichen.
fn get_value_from_team_code(code: &[u8; CAPACITY], start: usize, length: u32) -> u32 {
    let mut val: u32 = 0;
    let mut position: u32 = 0;
    while code[start + position as usize] != 0 && position < length {
        let c = code[start + position as usize];
        let ciffer_val: u32 = if c.is_ascii_digit() {
            (c - b'0') as u32
        } else if c.is_ascii_uppercase() {
            10 + (c - b'A') as u32
        } else {
            0
        };
        val = val.wrapping_mul(BASE);
        val = val.wrapping_add(ciffer_val);
        position += 1;
    }
    val
}

fn count_digits(mut value: u32) -> u32 {
    let mut n = 1;
    while value >= BASE {
        value /= BASE;
        n += 1;
    }
    n
}

/// Kodiert `value` in `n_digits` Zeichen (0 = so viele wie nötig) ab `code[at]`, danach NUL.
fn number_to_team_code(mut value: u32, code: &mut [u8; CAPACITY], at: usize, mut n_digits: u32) {
    if n_digits == 0 {
        n_digits = count_digits(value);
    }
    let mut p = at + n_digits as usize;
    code[p] = 0;
    loop {
        p -= 1;
        let digit_value = value % BASE;
        value /= BASE;
        code[p] = if digit_value < 10 {
            b'0' + digit_value as u8
        } else {
            b'A' + (digit_value - 10) as u8
        };
        if p == at {
            break;
        }
    }
}

fn convert_bearing_to_team_code(bearing: Angle, code: &mut [u8; CAPACITY]) {
    let value = uround(bearing.as_bearing().native_value() / angle_factor().native_value());
    number_to_team_code(value, code, 0, 2);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TeamCode {
    pub code: [u8; CAPACITY],
}

impl Default for TeamCode {
    fn default() -> Self {
        Self::zeroed()
    }
}

impl TeamCode {
    pub fn zeroed() -> Self {
        Self { code: [0; CAPACITY] }
    }

    pub fn clear(&mut self) {
        self.code[0] = 0;
    }

    pub fn is_defined(&self) -> bool {
        self.code[0] != 0
    }

    /// Der Code als Byte-Folge bis zur NUL-Marke (GetCode).
    pub fn get_code(&self) -> &[u8] {
        let n = self.code.iter().position(|&b| b == 0).unwrap_or(CAPACITY);
        &self.code[..n]
    }

    pub fn get_bearing(&self) -> Angle {
        // die ersten zwei Stellen
        let value = get_value_from_team_code(&self.code, 0, 2);
        (angle_factor() * value as f64).as_bearing()
    }

    pub fn get_range(&self) -> f64 {
        // die Stellen 3 bis 5
        let value = get_value_from_team_code(&self.code, 2, 3);
        value.wrapping_mul(100) as f64
    }

    pub fn get_location(&self, reference: GeoPoint) -> GeoPoint {
        let bearing = self.get_bearing();
        let distance = self.get_range();
        find_latitude_longitude(&reference, bearing, distance)
    }

    pub fn update(&mut self, bearing: Angle, range: f64) {
        convert_bearing_to_team_code(bearing, &mut self.code);
        number_to_team_code(uround(range / 100.0), &mut self.code, 2, 0);
    }

    /// Update(const char *): StaticString-Zuweisung (abgeschnitten auf 9 Zeichen, Rest des Puffers bleibt).
    pub fn update_code(&mut self, text: &[u8]) {
        let len = text.iter().position(|&b| b == 0).unwrap_or(text.len()).min(CAPACITY - 1);
        self.code[..len].copy_from_slice(&text[..len]);
        self.code[len] = 0;
    }
}
