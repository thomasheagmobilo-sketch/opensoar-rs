// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! FLARM/Id.cpp/.hpp: FlarmId ist ein uint32; 0 = undefiniert.
use nmea::c_parse::strtol;

pub const UNDEFINED: u32 = 0;

pub fn is_defined(id: u32) -> bool {
    id != UNDEFINED
}

/// FlarmId::Parse: strtol(input, &end, 16) mit 64-Bit-long, auf uint32 gekürzt. Liefert (Id, Ende).
pub fn parse(input: &[u8], start: usize) -> (u32, usize) {
    let (v, end) = strtol(input, start, 16);
    (v as u32, end)
}

/// FlarmId::Format: "{:X}" (Großbuchstaben, ohne führende Nullen)
pub fn format(id: u32) -> Vec<u8> {
    format!("{:X}", id).into_bytes()
}
