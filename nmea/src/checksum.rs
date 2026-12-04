// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! NMEA/Checksum.cpp + Checksum.hpp (Nicht-Apple-Zweig: Prüfsumme bis zum LETZTEN '*').
use crate::c_parse::strtoul;

pub fn nmea_checksum(src: &[u8]) -> u8 {
    let mut s = src;
    if !s.is_empty() && (s[0] == b'$' || s[0] == b'!') {
        s = &s[1..];
    }
    s.iter().fold(0u8, |a, &c| a ^ c)
}

/// `p` ohne abschließendes NUL.
pub fn verify_nmea_checksum(p: &[u8]) -> bool {
    let asterisk = match p.iter().rposition(|&c| c == b'*') {
        Some(a) => a,
        None => return false,
    };
    let cs = asterisk + 1;
    let (v, endptr) = strtoul(p, cs, 16);
    if endptr == cs || endptr < p.len() || v >= 0x100 {
        return false;
    }
    nmea_checksum(&p[..asterisk]) == v as u8
}

/// AppendNMEAChecksum: hängt "*%02X" an.
pub fn append_nmea_checksum(p: &mut Vec<u8>) {
    let c = nmea_checksum(p);
    p.extend_from_slice(format!("*{:02X}", c).as_bytes());
}
