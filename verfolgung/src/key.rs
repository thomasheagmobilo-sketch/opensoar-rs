// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Tracking/SkyLines/Key.cpp: Schluesselerzeugung. Die Zufallswerte und die
//! Systemquellen (MAC, /dev/urandom) kommen als Parameter; der Kontrollfluss ist
//! der des Originals.

fn replace_highest_byte64(value: u64, new_highest_byte: u64) -> u64 {
    (value & !(0xffu64 << 56)) | (new_highest_byte << 56)
}

#[allow(clippy::too_many_arguments)]
fn make_uint64(a: u8, b: u8, c: u8, d: u8, e: u8, f: u8, g: u8, h: u8) -> u64 {
    u64::from_be_bytes([a, b, c, d, e, f, g, h])
}

/// GenerateKey(): `mac` = MAC von wlan0/eth0 (nur Linux), `urandom` = 8 Byte
/// aus /dev/urandom (nur Linux), `rand1`/`rand2` = erste/zweite rand()-Ziehung.
pub fn generate_key(mac: Option<[u8; 6]>, urandom: Option<u64>, rand1: i32, rand2: i32) -> u64 {
    if let Some(m) = mac {
        // uint8_t-Parameter: rand() wird auf 8 Bit abgeschnitten
        return make_uint64(0x01, rand1 as u8, m[0], m[1], m[2], m[3], m[4], m[5]);
    }
    if let Some(key) = urandom {
        return replace_highest_byte64(key, 0x02);
    }
    replace_highest_byte64(((rand1 as u64) << 32) | rand2 as u64, 0x03)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Linux-Zweige von Key.cpp (nicht per Differenztest vergleichbar, da die Mac-Referenz sie nicht kompiliert):
    // handgerechnete Vektoren.
    #[test]
    fn mac_zweig() {
        // 0x01, rand() auf 8 Bit gekuerzt (0x1234 -> 0x34), danach die sechs MAC-Byte
        assert_eq!(generate_key(Some([1, 2, 3, 4, 5, 6]), None, 0x1234, 0), 0x0134_0102_0304_0506);
        // das MAC-Ergebnis hat Vorrang vor /dev/urandom
        assert_eq!(generate_key(Some([0xff; 6]), Some(0), 0xff, 0), 0x01ff_ffff_ffff_ffff);
    }

    #[test]
    fn urandom_zweig() {
        // hoechstes Byte wird durch 0x02 ersetzt, der Rest bleibt
        assert_eq!(generate_key(None, Some(0xffff_ffff_ffff_ffff), 7, 7), 0x02ff_ffff_ffff_ffff);
        assert_eq!(generate_key(None, Some(0x1122_3344_5566_7788), 7, 7), 0x0222_3344_5566_7788);
    }

    #[test]
    fn rand_zweig() {
        assert_eq!(generate_key(None, None, 0x1234_5678, 0x1abc_def0), 0x0334_5678_1abc_def0);
    }
}
