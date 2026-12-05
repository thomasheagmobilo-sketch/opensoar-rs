// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// RadioFrequency.hpp (ohne Format/Parse: Zeichenketten-Hilfen, in w5.1 nicht gebraucht)

const BASE_KHZ: u32 = 100000;
const MIN_KHZ: u32 = BASE_KHZ + 18000;
const MAX_KHZ: u32 = BASE_KHZ + 37000;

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

    /// C++: f.SetKiloHertz(mhz * 1000.0 + 0.49) (double -> unsigned; negative Werte sind dort undefiniert).
    pub fn convert(mhz: f64) -> Self {
        let mut f = Self::null();
        f.set_kilo_hertz((mhz * 1000.0 + 0.49) as u32);
        f
    }

    pub fn is_defined(&self) -> bool {
        self.value != 0
    }

    pub fn get_kilo_hertz(&self) -> u32 {
        BASE_KHZ + self.value as u32
    }

    #[allow(clippy::manual_is_multiple_of)] // bitgleich zu C++: Ganzzahlausdruck wie Original
    pub fn set_kilo_hertz(&mut self, khz: u32) {
        self.value = if (MIN_KHZ..MAX_KHZ).contains(&khz) && khz % 5 == 0 && khz % 25 != 20 {
            (khz - BASE_KHZ) as u16
        } else {
            0
        };
    }

    pub fn offset_kilo_hertz(&mut self, khz_offset: i32) {
        let mut new_khz = self.get_kilo_hertz().wrapping_add(khz_offset as u32);
        if new_khz % 25 == 20 {
            if khz_offset > 0 {
                new_khz = new_khz.wrapping_add(5);
            } else {
                new_khz = new_khz.wrapping_sub(5);
            }
        }
        self.set_kilo_hertz(new_khz);
    }
}

impl RadioFrequency {
    /// RadioFrequency::Clear() (w8a): *this = Null().
    pub fn clear(&mut self) {
        *self = Self::null();
    }
}
