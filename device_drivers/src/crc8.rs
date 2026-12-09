// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! util/CRC8.hpp: CRC-8 mit Polynom 0x69 (LX Eos/Era).

const POLY: u8 = 0x69;

/// UpdateCRC8(std::byte d, std::byte crc): ein Byte.
pub fn update_crc8_byte(mut d: u8, mut crc: u8) -> u8 {
    for _ in 0..8 {
        let tmp = crc ^ d;
        crc <<= 1;
        d <<= 1;
        if tmp & 0x80 != 0 {
            crc ^= POLY;
        }
    }
    crc
}

/// UpdateCRC8(std::span<const std::byte> src, std::byte crc)
pub fn update_crc8(src: &[u8], crc: u8) -> u8 {
    src.iter().fold(crc, |c, &d| update_crc8_byte(d, c))
}
