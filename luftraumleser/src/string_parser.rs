// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! util/StringParser.hxx (StringParser<char>) auf einem NUL-terminierten Byte-Puffer.
//! Lesen hinter dem Ende liefert 0 (wie das NUL des C-Strings); `pop_front` rückt auch hinter das NUL vor,
//! was der Parser nie zu einem Lesezugriff nutzt (am Original geprüft: danach folgt nur ein switch ohne Treffer).

use profile_core::number_parser::{parse_double, parse_unsigned};

/// IsWhitespaceNotNull: ch > 0 && ch <= 0x20 mit `char` (Android: unsigned, Mac: signed).
/// Bytes >= 0x80 sind bei signed char negativ (-> false), bei unsigned char > 0x20 (-> false): gleiches Ergebnis.
pub fn is_whitespace_not_null(ch: u8) -> bool {
    ch > 0 && ch <= 0x20
}

/// IsWhitespaceOrNull: (unsigned char)ch <= 0x20
pub fn is_whitespace_or_null(ch: u8) -> bool {
    ch <= 0x20
}

pub struct StringParser<'a> {
    s: &'a [u8],
    p: usize,
}

impl<'a> StringParser<'a> {
    /// `s` ist der C-String; Bytes ab dem ersten NUL gelten nicht (wird hier abgeschnitten).
    pub fn new(s: &'a [u8]) -> Self {
        let n = s.iter().position(|&c| c == 0).unwrap_or(s.len());
        StringParser { s: &s[..n], p: 0 }
    }

    fn at(&self, i: usize) -> u8 {
        if i < self.s.len() { self.s[i] } else { 0 }
    }

    /// c_str(): Rest ab der aktuellen Position (ohne NUL)
    pub fn c_str(&self) -> &'a [u8] {
        if self.p >= self.s.len() { &self.s[self.s.len()..] } else { &self.s[self.p..] }
    }

    pub fn front(&self) -> u8 {
        self.at(self.p)
    }

    pub fn pop_front(&mut self) -> u8 {
        let v = self.front();
        self.skip(1);
        v
    }

    pub fn is_empty(&self) -> bool {
        self.front() == 0
    }

    pub fn strip(&mut self) {
        while is_whitespace_not_null(self.front()) {
            self.p += 1;
        }
    }

    fn rest_nul(&self) -> Vec<u8> {
        let mut v = self.c_str().to_vec();
        v.push(0);
        v
    }

    /// ReadUnsigned(10): strtoul, auf unsigned gekürzt; None bei endptr == p
    pub fn read_unsigned(&mut self) -> Option<u32> {
        let b = self.rest_nul();
        let (v, end) = parse_unsigned(&b, 10);
        if end == 0 {
            return None;
        }
        self.p += end;
        Some(v)
    }

    pub fn read_double(&mut self) -> Option<f64> {
        let b = self.rest_nul();
        let (v, end) = parse_double(&b);
        if end == 0 {
            return None;
        }
        self.p += end;
        Some(v)
    }

    /// strcasecmp(p, value) == 0 (C-Locale: nur ASCII-Buchstaben)
    pub fn match_all_ignore_case(&self, value: &[u8]) -> bool {
        string_is_equal_ignore_case(self.c_str(), value)
    }

    pub fn match_char(&self, value: u8) -> bool {
        self.front() == value
    }

    /// strncasecmp(p, other, size) == 0
    pub fn match_ignore_case(&self, other: &[u8]) -> bool {
        starts_with_ignore_case(self.c_str(), other)
    }

    pub fn skip(&mut self, n: usize) {
        self.p += n;
    }

    pub fn skip_whitespace(&mut self) -> bool {
        let m = is_whitespace_not_null(self.front());
        if m {
            self.skip(1);
        }
        m
    }

    pub fn skip_match(&mut self, value: u8) -> bool {
        let m = self.match_char(value);
        if m {
            self.skip(1);
        }
        m
    }

    pub fn skip_match_ignore_case(&mut self, other: &[u8]) -> bool {
        let m = self.match_ignore_case(other);
        if m {
            self.skip(other.len());
        }
        m
    }

    pub fn skip_word(&mut self) -> bool {
        while !self.is_empty() {
            if is_whitespace_or_null(self.pop_front()) {
                self.strip();
                return true;
            }
        }
        false
    }
}

fn lower(c: u8) -> u8 {
    c.to_ascii_lowercase()
}

/// StringIsEqualIgnoreCase(a, b) = strcasecmp == 0 auf C-Strings (Enden bei NUL bzw. Sliceende)
pub fn string_is_equal_ignore_case(a: &[u8], b: &[u8]) -> bool {
    let mut i = 0;
    loop {
        let x = if i < a.len() { a[i] } else { 0 };
        let y = if i < b.len() { b[i] } else { 0 };
        if lower(x) != lower(y) {
            return false;
        }
        if x == 0 {
            return true;
        }
        i += 1;
    }
}

/// StringStartsWithIgnoreCase(haystack, needle) = strncasecmp(haystack, needle, needle.len()) == 0
pub fn starts_with_ignore_case(haystack: &[u8], needle: &[u8]) -> bool {
    for (i, &n) in needle.iter().enumerate() {
        let x = if i < haystack.len() { haystack[i] } else { 0 };
        if lower(x) != lower(n) {
            return false;
        }
        if x == 0 {
            // beide NUL: strncasecmp stoppt (Needle hat kein NUL, also unerreichbar außer bei n == 0)
            return true;
        }
    }
    true
}
