// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

pub fn rounding_right_shift<T>(value: T, bits: u32) -> T
where
    T: std::ops::Add<Output = T>
        + std::ops::Shr<u32, Output = T>
        + std::ops::Shl<u32, Output = T>
        + From<u8>
        + Copy,
{
    let one = T::from(1);
    (value + (one << (bits - 1))) >> bits
}
