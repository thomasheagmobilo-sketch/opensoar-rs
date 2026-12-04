// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! util/CRC16CCITT.hpp/.cpp: Tabelle beim ersten Aufruf aus Polynom 0x1021 erzeugt;
//! Gleichheit mit der Originaltabelle wird im Prüfbefehl `crc` für alle 256 Einträge belegt.

fn make_table() -> [u16; 256] {
    let mut t = [0u16; 256];
    for (i, e) in t.iter_mut().enumerate() {
        let mut c = (i as u16) << 8;
        for _ in 0..8 {
            c = if c & 0x8000 != 0 { (c << 1) ^ 0x1021 } else { c << 1 };
        }
        *e = c;
    }
    t
}

static TABLE: std::sync::OnceLock<[u16; 256]> = std::sync::OnceLock::new();

pub fn crc16_ccitt_table() -> &'static [u16; 256] {
    TABLE.get_or_init(make_table)
}

pub fn update_crc16_ccitt_byte(octet: u8, crc: u16) -> u16 {
    (crc << 8) ^ crc16_ccitt_table()[((crc >> 8) ^ octet as u16) as usize]
}

pub fn update_crc16_ccitt(data: &[u8], crc: u16) -> u16 {
    let mut crc = crc;
    for &b in data {
        crc = update_crc16_ccitt_byte(b, crc);
    }
    crc
}
