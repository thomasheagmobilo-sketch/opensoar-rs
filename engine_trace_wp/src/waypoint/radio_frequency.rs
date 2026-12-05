// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::util::string_util::{StringParser, parse_decimal};

const BASE_KHZ: u32 = 100000;
const MIN_KHZ: u32 = BASE_KHZ + 18000;
const MAX_KHZ: u32 = BASE_KHZ + 37000;

fn uround(x: f64) -> u32 {
    (x + 0.5) as u32
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct RadioFrequency {
    value: u16,
}

impl RadioFrequency {
    pub const fn null() -> Self {
        Self { value: 0 }
    }

    pub fn from_kilo_hertz(khz: u32) -> Self {
        let mut f = Self::null();
        f.set_kilo_hertz(khz);
        f
    }

    pub fn from_mega_kilo_hertz(mhz: u32, khz: u32) -> Self {
        let mut f = Self::null();
        f.set_kilo_hertz(mhz.wrapping_mul(1000).wrapping_add(khz));
        f
    }

    pub fn convert(mhz: f64) -> Self {
        let mut f = Self::null();
        f.set_kilo_hertz((mhz * 1000.0 + 0.49) as u32);
        f
    }

    pub const fn is_defined(&self) -> bool {
        self.value != 0
    }

    pub fn clear(&mut self) {
        *self = Self::null();
    }

    pub fn get_kilo_hertz(&self) -> u32 {
        assert!(self.is_defined());
        BASE_KHZ + self.value as u32
    }

    #[allow(clippy::manual_is_multiple_of)] // bitgleich zu C++: Ganzzahlausdruck wie Original
    #[allow(clippy::manual_range_contains)] // bitgleich zu C++: NaN-Verhalten von x<a||x>b
    pub fn set_kilo_hertz(&mut self, khz: u32) {
        self.value = if (khz >= MIN_KHZ && khz < MAX_KHZ) && (khz % 5 == 0) && (khz % 25 != 20) {
            (khz - BASE_KHZ) as u16
        } else {
            0
        };
    }

    pub fn offset_kilo_hertz(&mut self, khz_offset: i32) {
        let mut new_khz = self.get_kilo_hertz().wrapping_add(khz_offset as u32);
        if (new_khz % 25) == 20 {
            new_khz = new_khz.wrapping_add(if khz_offset > 0 { 5 } else { 5u32.wrapping_neg() });
        }
        self.set_kilo_hertz(new_khz);
    }

    /// Format: "%u.%03u" oder None
    pub fn format(&self) -> Option<String> {
        if !self.is_defined() {
            return None;
        }
        let mut khz = self.get_kilo_hertz();
        let mhz = khz / 1000;
        khz %= 1000;
        Some(format!("{}.{:03}", mhz, khz))
    }

    pub fn parse(src: &str) -> Self {
        let mhz = match parse_decimal(src) {
            Some(v) => v,
            None => return Self::null(),
        };
        // Original: "mhz < MIN && mhz > MAX" (nie wahr) - unverändert übernommen
        if mhz < MIN_KHZ as f64 / 1000. && mhz > MAX_KHZ as f64 / 1000. {
            return Self::null();
        }
        Self::from_kilo_hertz(uround(mhz * 1000.))
    }

    pub fn parse_parser(src: &mut StringParser) -> Self {
        match src.read_double() {
            Some(mut mhz) => {
                if src.skip_match_ignore_case("MHz") {
                    mhz *= 1.0;
                } else if src.skip_match_ignore_case("kHz") {
                    mhz /= 1000.0;
                }
                Self::from_kilo_hertz(uround(mhz * 1000.))
            }
            None => Self { value: 0 },
        }
    }
}
