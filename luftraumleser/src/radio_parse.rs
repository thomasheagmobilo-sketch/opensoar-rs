// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! util/DecimalParser.cxx (ParseDecimal) und RadioFrequency::Parse(std::string_view) auf Bytes.

use engine_airspace::radio_frequency::RadioFrequency;

/// std::from_chars für uint_least64_t (Basis 10): Ziffernfolge ab Anfang; None bei keiner Ziffer oder Überlauf.
fn from_chars_u64(s: &[u8]) -> Option<(u64, usize)> {
    let mut i = 0;
    let mut v: u64 = 0;
    while i < s.len() && s[i].is_ascii_digit() {
        v = v.checked_mul(10)?.checked_add((s[i] - b'0') as u64)?;
        i += 1;
    }
    if i == 0 { None } else { Some((v, i)) }
}

/// ParseDecimal(std::string_view)
pub fn parse_decimal(b: &[u8]) -> Option<f64> {
    let mut first = 0usize;
    let last = b.len();
    if first == last {
        return None;
    }
    let mut negative = false;
    if b[first] == b'-' {
        negative = true;
        first += 1;
    } else if b[first] == b'+' {
        first += 1;
    }
    if first == last {
        return None;
    }
    let mut integer_part: u64 = 0;
    if b[first] != b'.' {
        let (v, n) = from_chars_u64(&b[first..])?;
        integer_part = v;
        first += n;
    }
    let mut value = integer_part as f64;
    if first != last {
        if b[first] != b'.' {
            return None;
        }
        first += 1;
        if first != last {
            let (frac, n) = from_chars_u64(&b[first..])?;
            if first + n != last {
                return None;
            }
            let fractional_length = (last - first) as i32;
            value += frac as f64 * 10f64.powf(-(fractional_length as f64));
        }
    }
    if negative {
        value = -value;
    }
    Some(value)
}

/// uround: (unsigned)(x + 0.5). Für x + 0.5 außerhalb von [0, 2^32) ist das Original undefiniert (Rust: Sättigung).
fn uround(x: f64) -> u32 {
    (x + 0.5) as u32
}

/// RadioFrequency::Parse(std::string_view). Die Bereichsprüfung `mhz < MIN && mhz > MAX` des Originals ist
/// nie wahr und entfällt (FromKiloHertz prüft den Bereich selbst).
pub fn radio_frequency_parse(src: &[u8]) -> RadioFrequency {
    let mhz = match parse_decimal(src) {
        Some(v) => v,
        None => return RadioFrequency::null(),
    };
    RadioFrequency::from_kilo_hertz(uround(mhz * 1000.0))
}
