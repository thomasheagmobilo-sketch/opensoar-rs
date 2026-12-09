// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Übersetzung der benötigten Teile von util/StringUtil.cpp und util/DecimalParser.cxx

/// NormalizeSearchString: nur ASCII-Buchstaben und -Ziffern, in Großbuchstaben
pub fn normalize_search_string<S: AsRef<[u8]> + ?Sized>(src: &S) -> Vec<u8> {
    src.as_ref().iter().copied()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

fn from_chars_u64(s: &[u8]) -> Option<(u64, usize)> {
    // std::from_chars: Ziffernfolge ab Anfang; Fehler bei keiner Ziffer oder Überlauf
    let mut i = 0;
    let mut v: u64 = 0;
    while i < s.len() && s[i].is_ascii_digit() {
        v = v.checked_mul(10)?.checked_add((s[i] - b'0') as u64)?;
        i += 1;
    }
    if i == 0 { None } else { Some((v, i)) }
}

/// ParseDecimal (util/DecimalParser.cxx)
pub fn parse_decimal(src: &str) -> Option<f64> {
    let b = src.as_bytes();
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

/// Teil von util/StringParser.hxx (nur was RadioFrequency::Parse braucht)
pub struct StringParser<'a> {
    s: &'a [u8],
    p: usize,
}

impl<'a> StringParser<'a> {
    pub fn new(s: &'a str) -> Self {
        Self { s: s.as_bytes(), p: 0 }
    }

    pub fn c_str(&self) -> &'a [u8] {
        &self.s[self.p..]
    }

    /// ReadDouble über strtod: nur Dezimalschreibweise (Vorzeichen, Ziffern, Punkt,
    /// Exponent) und führende Leerzeichen; hex/inf/nan werden NICHT erkannt.
    pub fn read_double(&mut self) -> Option<f64> {
        let s = &self.s[self.p..];
        let mut i = 0;
        while i < s.len() && matches!(s[i], b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r') {
            i += 1;
        }
        let start = i;
        if i < s.len() && (s[i] == b'+' || s[i] == b'-') {
            i += 1;
        }
        // strtod: "inf"/"infinity"/"nan"/"nan(...)" und Hex-Gleitkomma (0x...[.][p...])
        {
            let neg = s.get(start) == Some(&b'-');
            let rest = &s[i..];
            let lower = |n: usize| -> Vec<u8> { rest.iter().take(n).map(|c| c.to_ascii_lowercase()).collect() };
            if lower(8) == b"infinity" {
                self.p += i + 8;
                return Some(if neg { f64::NEG_INFINITY } else { f64::INFINITY });
            }
            if lower(3) == b"inf" {
                self.p += i + 3;
                return Some(if neg { f64::NEG_INFINITY } else { f64::INFINITY });
            }
            if lower(3) == b"nan" {
                let mut j = 3;
                if rest.get(j) == Some(&b'(') {
                    let mut k = j + 1;
                    while k < rest.len() && (rest[k].is_ascii_alphanumeric() || rest[k] == b'_') {
                        k += 1;
                    }
                    if rest.get(k) == Some(&b')') {
                        j = k + 1;
                    }
                }
                self.p += i + j;
                let nan = f64::NAN;
                return Some(if neg { -nan } else { nan });
            }
            if rest.len() >= 2 && rest[0] == b'0' && (rest[1] == b'x' || rest[1] == b'X') {
                let mut j = 2;
                let mut mant: u64 = 0;
                let mut dropped: i32 = 0;
                let mut nd = 0usize;
                let mut frac_digits: i32 = 0;
                let mut seen_dot = false;
                loop {
                    match rest.get(j) {
                        Some(c) if c.is_ascii_hexdigit() => {
                            let v = (*c as char).to_digit(16).unwrap() as u64;
                            if mant >> 60 == 0 {
                                mant = (mant << 4) | v;
                                if seen_dot {
                                    frac_digits += 1;
                                }
                            } else if !seen_dot {
                                dropped += 1;
                            }
                            nd += 1;
                            j += 1;
                        }
                        Some(b'.') if !seen_dot => {
                            seen_dot = true;
                            j += 1;
                        }
                        _ => break,
                    }
                }
                if nd > 0 {
                    let mut e: i32 = 0;
                    if matches!(rest.get(j), Some(b'p') | Some(b'P')) {
                        let mut k = j + 1;
                        let mut eneg = false;
                        if matches!(rest.get(k), Some(b'+') | Some(b'-')) {
                            eneg = rest[k] == b'-';
                            k += 1;
                        }
                        let es = k;
                        let mut ev: i32 = 0;
                        while k < rest.len() && rest[k].is_ascii_digit() {
                            ev = ev.saturating_mul(10).saturating_add((rest[k] - b'0') as i32);
                            k += 1;
                        }
                        if k > es {
                            e = if eneg { -ev } else { ev };
                            j = k;
                        }
                    }
                    let v = mant as f64 * 2f64.powi(e - 4 * frac_digits + 4 * dropped);
                    self.p += i + j;
                    return Some(if neg { -v } else { v });
                }
                // "0x" ohne Hexziffer: strtod liest nur die "0"
                self.p += i + 1;
                return Some(if neg { -0.0 } else { 0.0 });
            }
        }
        let ds = i;
        while i < s.len() && s[i].is_ascii_digit() {
            i += 1;
        }
        let mut nd = i - ds;
        if i < s.len() && s[i] == b'.' {
            let j = i + 1;
            let mut k = j;
            while k < s.len() && s[k].is_ascii_digit() {
                k += 1;
            }
            nd += k - j;
            if nd > 0 {
                i = k;
            }
        }
        if nd == 0 {
            return None;
        }
        if i < s.len() && (s[i] == b'e' || s[i] == b'E') {
            let mut j = i + 1;
            if j < s.len() && (s[j] == b'+' || s[j] == b'-') {
                j += 1;
            }
            let es = j;
            while j < s.len() && s[j].is_ascii_digit() {
                j += 1;
            }
            if j > es {
                i = j;
            }
        }
        let text = std::str::from_utf8(&s[start..i]).ok()?;
        let v: f64 = text.parse().ok()?;
        self.p += i;
        Some(v)
    }

    pub fn match_ignore_case(&self, other: &str) -> bool {
        let o = other.as_bytes();
        let s = &self.s[self.p..];
        s.len() >= o.len() && s[..o.len()].eq_ignore_ascii_case(o)
    }

    pub fn skip_match_ignore_case(&mut self, other: &str) -> bool {
        let m = self.match_ignore_case(other);
        if m {
            self.p += other.len();
        }
        m
    }
}
