// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/IMI/Protocol/Checksum.cpp

use crate::crc16::update_crc16_ccitt;

pub fn crc16_checksum(message: &[u8]) -> u16 {
    update_crc16_ccitt(message, 0xffff)
}

pub fn fix_checksum(message: &[u8]) -> u8 {
    let mut checksum: u8 = 0;
    for &b in message {
        checksum ^= b;
    }
    if checksum == 0xFF {
        checksum = 0xAA;
    }
    checksum
}
