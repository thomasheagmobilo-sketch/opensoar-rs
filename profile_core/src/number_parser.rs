// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! util/NumberParser.hpp (ParseDouble/Unsigned/Int/Uint64/Int64) über einen Nachbau von strtod/strtol/strtoul
//! (C-Locale, LP64: long = 64 Bit) auf Byte-Puffern. Der Puffer gilt als NUL-terminiert: Positionen ab
//! `buf.len()` lesen als 0. Rückgabe: (Wert, Endposition). Ohne Umwandlung ist die Endposition = Startposition.
//! Der Rumpf stammt aus nmea/c_parse.rs und ist hier um die Basis 0 (Präfix-Erkennung) erweitert.
//! NICHT übersetzt: NumberParser.hxx (std::from_chars-Vorlagen; nur TrackingProfile benutzt sie).

use crate::cstr::at;

pub fn is_space(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r')
}

fn hex_val(c: u8) -> Option<u32> {
    match c {
        b'0'..=b'9' => Some((c - b'0') as u32),
        b'a'..=b'f' => Some((c - b'a') as u32 + 10),
        b'A'..=b'F' => Some((c - b'A') as u32 + 10),
        _ => None,
    }
}

/// Ziffernwert für Basen bis 36 (0-9, a-z, A-Z) wie strtol
fn digit_val(c: u8) -> Option<u32> {
    match c {
        b'0'..=b'9' => Some((c - b'0') as u32),
        b'a'..=b'z' => Some((c - b'a') as u32 + 10),
        b'A'..=b'Z' => Some((c - b'A') as u32 + 10),
        _ => None,
    }
}

fn matches_ci(buf: &[u8], i: usize, word: &[u8]) -> bool {
    word.iter().enumerate().all(|(k, w)| at(buf, i + k).to_ascii_lowercase() == *w)
}

/// 2^k exakt (k im normalen Bereich), sonst schrittweise skaliert.
fn ldexp(mut x: f64, mut k: i64) -> f64 {
    while k > 1000 {
        x *= f64::from_bits(((1000 + 1023) as u64) << 52);
        k -= 1000;
        if x.is_infinite() {
            return x;
        }
    }
    while k < -1000 {
        x *= f64::from_bits(((-1000 + 1023) as u64) << 52);
        k += 1000;
        if x == 0.0 {
            return x;
        }
    }
    x * f64::from_bits(((k + 1023) as u64) << 52)
}

#[allow(clippy::manual_ignore_case_cmp)] // Ausdruck wie C++
pub fn strtod(buf: &[u8], start: usize) -> (f64, usize) {
    let mut i = start;
    while is_space(at(buf, i)) {
        i += 1;
    }
    let mut neg = false;
    if at(buf, i) == b'+' || at(buf, i) == b'-' {
        neg = at(buf, i) == b'-';
        i += 1;
    }
    let sign = |v: f64| if neg { -v } else { v };
    let c = at(buf, i);
    // inf / infinity / nan / nan(...)
    if c.to_ascii_lowercase() == b'i' {
        if matches_ci(buf, i, b"infinity") {
            return (sign(f64::INFINITY), i + 8);
        }
        if matches_ci(buf, i, b"inf") {
            return (sign(f64::INFINITY), i + 3);
        }
        return (0.0, start);
    }
    if c.to_ascii_lowercase() == b'n' {
        if matches_ci(buf, i, b"nan") {
            let mut j = i + 3;
            if at(buf, j) == b'(' {
                let mut k = j + 1;
                while at(buf, k).is_ascii_alphanumeric() || at(buf, k) == b'_' {
                    k += 1;
                }
                if at(buf, k) == b')' {
                    j = k + 1;
                }
            }
            return (sign(f64::NAN), j);
        }
        return (0.0, start);
    }
    // Hex-Gleitkommazahl
    if c == b'0' && (at(buf, i + 1) == b'x' || at(buf, i + 1) == b'X') {
        let mut j = i + 2;
        let mut mant: u128 = 0;
        let mut sticky = false;
        let mut digits = 0usize;
        let mut exp: i64 = 0;
        let mut sig_digits = 0usize;
        let mut after_dot = false;
        let mut any = false;
        loop {
            let ch = at(buf, j);
            if ch == b'.' && !after_dot {
                after_dot = true;
                j += 1;
                continue;
            }
            match hex_val(ch) {
                Some(v) => {
                    any = true;
                    digits += 1;
                    if sig_digits < 28 {
                        mant = mant * 16 + v as u128;
                        if mant != 0 {
                            sig_digits += 1;
                        }
                        if after_dot {
                            exp -= 4;
                        }
                    } else {
                        if v != 0 {
                            sticky = true;
                        }
                        if !after_dot {
                            exp += 4;
                        }
                    }
                    j += 1;
                }
                None => break,
            }
        }
        let _ = digits;
        if !any {
            // "0x" ohne Hexziffer: nur "0" wird gelesen
            return (sign(0.0), i + 1);
        }
        if (at(buf, j) == b'p' || at(buf, j) == b'P') && {
            let mut k = j + 1;
            if at(buf, k) == b'+' || at(buf, k) == b'-' {
                k += 1;
            }
            at(buf, k).is_ascii_digit()
        } {
            j += 1;
            let mut eneg = false;
            if at(buf, j) == b'+' || at(buf, j) == b'-' {
                eneg = at(buf, j) == b'-';
                j += 1;
            }
            let mut e: i64 = 0;
            while at(buf, j).is_ascii_digit() {
                if e < 100_000_000 {
                    e = e * 10 + (at(buf, j) - b'0') as i64;
                }
                j += 1;
            }
            exp += if eneg { -e } else { e };
        }
        if mant == 0 {
            return (sign(0.0), j);
        }
        // auf 64 Bit normieren, Rest als Sticky in das niedrigste Bit
        let mut m = mant;
        let mut ex = exp;
        while m >> 64 != 0 {
            if m & 1 != 0 {
                sticky = true;
            }
            m >>= 1;
            ex += 1;
        }
        let mut m64 = m as u64;
        if sticky {
            m64 |= 1;
        }
        return (sign(ldexp(m64 as f64, ex)), j);
    }
    // Dezimal
    let ds = i;
    let mut j = i;
    let mut nd = 0usize;
    while at(buf, j).is_ascii_digit() {
        j += 1;
        nd += 1;
    }
    if at(buf, j) == b'.' {
        let mut k = j + 1;
        let mut fd = 0usize;
        while at(buf, k).is_ascii_digit() {
            k += 1;
            fd += 1;
        }
        if nd + fd > 0 {
            j = k;
            nd += fd;
        }
    }
    if nd == 0 {
        return (0.0, start);
    }
    if at(buf, j) == b'e' || at(buf, j) == b'E' {
        let mut k = j + 1;
        if at(buf, k) == b'+' || at(buf, k) == b'-' {
            k += 1;
        }
        if at(buf, k).is_ascii_digit() {
            while at(buf, k).is_ascii_digit() {
                k += 1;
            }
            j = k;
        }
    }
    let s = std::str::from_utf8(&buf[ds..j]).unwrap();
    let v: f64 = s.parse().unwrap_or(0.0);
    (sign(v), j)
}

/// Gemeinsamer Teil von strtol/strtoul: liefert (Betrag mod 2^64, Überlauf, negativ, Ende, hatZiffern).
fn scan_int(buf: &[u8], start: usize, base: u32) -> (u64, bool, bool, usize, bool) {
    let mut i = start;
    while is_space(at(buf, i)) {
        i += 1;
    }
    let mut neg = false;
    if at(buf, i) == b'+' || at(buf, i) == b'-' {
        neg = at(buf, i) == b'-';
        i += 1;
    }
    let mut base = base;
    if (base == 0 || base == 16)
        && at(buf, i) == b'0'
        && (at(buf, i + 1) == b'x' || at(buf, i + 1) == b'X')
        && hex_val(at(buf, i + 2)).is_some()
    {
        i += 2;
        base = 16;
    } else if base == 0 {
        base = if at(buf, i) == b'0' { 8 } else { 10 };
    }
    let mut acc: u64 = 0;
    let mut overflow = false;
    let mut any = false;
    while let Some(v) = digit_val(at(buf, i)) {
        if v >= base {
            break;
        }
        any = true;
        match acc.checked_mul(base as u64).and_then(|a| a.checked_add(v as u64)) {
            Some(a) => acc = a,
            None => overflow = true,
        }
        i += 1;
    }
    if !any {
        return (0, false, false, start, false);
    }
    (acc, overflow, neg, i, true)
}

pub fn strtol(buf: &[u8], start: usize, base: u32) -> (i64, usize) {
    let (acc, overflow, neg, end, any) = scan_int(buf, start, base);
    if !any {
        return (0, start);
    }
    let v = if neg {
        if overflow || acc > (i64::MAX as u64) + 1 { i64::MIN } else { (acc as i64).wrapping_neg() }
    } else if overflow || acc > i64::MAX as u64 {
        i64::MAX
    } else {
        acc as i64
    };
    (v, end)
}

pub fn strtoul(buf: &[u8], start: usize, base: u32) -> (u64, usize) {
    let (acc, overflow, neg, end, any) = scan_int(buf, start, base);
    if !any {
        return (0, start);
    }
    let v = if overflow { u64::MAX } else if neg { acc.wrapping_neg() } else { acc };
    (v, end)
}

/// ParseDouble(p, &endptr) = strtod
pub fn parse_double(buf: &[u8]) -> (f64, usize) {
    strtod(buf, 0)
}

/// ParseUnsigned(p, &endptr, base) = (unsigned)strtoul
pub fn parse_unsigned(buf: &[u8], base: u32) -> (u32, usize) {
    let (v, e) = strtoul(buf, 0, base);
    (v as u32, e)
}

/// ParseInt(p, &endptr, base) = (int)strtol
pub fn parse_int(buf: &[u8], base: u32) -> (i32, usize) {
    let (v, e) = strtol(buf, 0, base);
    (v as i32, e)
}

/// ParseUint64(p, &endptr, base) = strtoull
pub fn parse_uint64(buf: &[u8], base: u32) -> (u64, usize) {
    strtoul(buf, 0, base)
}

/// ParseInt64(p, &endptr, base) = strtoll
pub fn parse_int64(buf: &[u8], base: u32) -> (i64, usize) {
    strtol(buf, 0, base)
}
