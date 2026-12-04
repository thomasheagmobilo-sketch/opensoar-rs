// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// strtod/strtol/strtoul mit C-Semantik (nur Dezimalzahlen; hex, inf, nan werden nicht unterstützt).
// Rückgabe: (Wert, Index des ersten nicht umgewandelten Zeichens; 0 bei ohne Umwandlung).

fn skip_ws(s: &[u8], mut i: usize) -> usize {
    while i < s.len() && matches!(s[i], b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r') {
        i += 1;
    }
    i
}

/// strtol (Basis 10), klemmt auf i64
pub fn strtol(s: &[u8]) -> (i64, usize) {
    let mut i = skip_ws(s, 0);
    let mut neg = false;
    if i < s.len() && (s[i] == b'+' || s[i] == b'-') {
        neg = s[i] == b'-';
        i += 1;
    }
    let start = i;
    let mut v: i128 = 0;
    while i < s.len() && s[i].is_ascii_digit() {
        v = v * 10 + (s[i] - b'0') as i128;
        if v > (1i128 << 80) {
            v = 1i128 << 80;
        }
        i += 1;
    }
    if i == start {
        return (0, 0);
    }
    let r = if neg { -v } else { v };
    let r = r.clamp(i64::MIN as i128, i64::MAX as i128);
    (r as i64, i)
}

/// strtoul (Basis 10): Minuszeichen negiert modulo 2^64, Überlauf -> u64::MAX
pub fn strtoul(s: &[u8]) -> (u64, usize) {
    let mut i = skip_ws(s, 0);
    let mut neg = false;
    if i < s.len() && (s[i] == b'+' || s[i] == b'-') {
        neg = s[i] == b'-';
        i += 1;
    }
    let start = i;
    let mut v: u128 = 0;
    let mut over = false;
    while i < s.len() && s[i].is_ascii_digit() {
        v = v * 10 + (s[i] - b'0') as u128;
        if v > u64::MAX as u128 {
            over = true;
            v = u64::MAX as u128 + 1;
        }
        i += 1;
    }
    if i == start {
        return (0, 0);
    }
    if over {
        return (u64::MAX, i);
    }
    let r = v as u64;
    (if neg { r.wrapping_neg() } else { r }, i)
}

/// strtod (nur Dezimal): größtes gültiges Präfix [ws][+-]ziffern[.ziffern][e[+-]ziffern]
pub fn strtod(s: &[u8]) -> (f64, usize) {
    let st = skip_ws(s, 0);
    let mut i = st;
    if i < s.len() && (s[i] == b'+' || s[i] == b'-') {
        i += 1;
    }
    let mut nd = 0;
    while i < s.len() && s[i].is_ascii_digit() {
        i += 1;
        nd += 1;
    }
    if i < s.len() && s[i] == b'.' {
        let mut j = i + 1;
        let mut fd = 0;
        while j < s.len() && s[j].is_ascii_digit() {
            j += 1;
            fd += 1;
        }
        if nd + fd > 0 {
            i = j;
            nd += fd;
        }
    }
    if nd == 0 {
        return (0.0, 0);
    }
    if i < s.len() && (s[i] == b'e' || s[i] == b'E') {
        let mut j = i + 1;
        if j < s.len() && (s[j] == b'+' || s[j] == b'-') {
            j += 1;
        }
        let ds = j;
        while j < s.len() && s[j].is_ascii_digit() {
            j += 1;
        }
        if j > ds {
            i = j;
        }
    }
    let txt = std::str::from_utf8(&s[st..i]).unwrap_or("0");
    let txt = txt.strip_prefix('+').unwrap_or(txt);
    (txt.parse::<f64>().unwrap_or(0.0), i)
}
