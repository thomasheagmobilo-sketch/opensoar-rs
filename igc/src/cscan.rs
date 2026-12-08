// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Nachbildung der in IGCParser.cpp benutzten libc-Funktionen `sscanf`
//! (Formate `%0Nu`, `%0Nd`, `%c`) und `strtoul` (Basis 10) nach dem
//! Verhalten der BSD-libc (macOS und Android/bionic).

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ScanFail {
    /// Eingabe endete vor der Umwandlung (sscanf liefert EOF, wenn noch nichts zugewiesen wurde).
    Eof,
    /// Zeichen passte nicht (sscanf liefert die Zahl bisheriger Zuweisungen).
    Match,
}

pub const fn is_space(c: u8) -> bool {
    c == b' ' || (c >= 9 && c <= 13)
}

pub const fn is_digit(c: u8) -> bool {
    c >= b'0' && c <= b'9'
}

/// Zugriff wie auf einen C-String: hinter dem Ende (und ab dem ersten NUL) 0.
pub fn at(s: &[u8], i: usize) -> u8 {
    if i < strlen(s) { s[i] } else { 0 }
}

/// `strlen`
pub fn strlen(s: &[u8]) -> usize {
    s.iter().position(|&b| b == 0).unwrap_or(s.len())
}

/// Abschneiden an der ersten NUL.
pub fn cstr(s: &[u8]) -> &[u8] {
    &s[..strlen(s)]
}

pub struct Scanner<'a> {
    s: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    pub fn new(s: &'a [u8]) -> Self {
        Self { s: cstr(s), pos: 0 }
    }

    fn peek(&self) -> Option<u8> {
        self.s.get(self.pos).copied()
    }

    /// `%0<width>u` -> unsigned (32 Bit); Vorzeichen zählen zur Breite,
    /// '-' negiert modulo 2^64 und wird auf 32 Bit abgeschnitten.
    pub fn read_u32(&mut self, width: usize) -> Result<u32, ScanFail> {
        self.read_integer(width).map(|(neg, v)| {
            let v = if neg { v.wrapping_neg() } else { v };
            v as u32
        })
    }

    /// `%0<width>d` -> int
    pub fn read_i32(&mut self, width: usize) -> Result<i32, ScanFail> {
        self.read_integer(width).map(|(neg, v)| {
            let v = if neg { v.wrapping_neg() } else { v };
            v as u32 as i32
        })
    }

    fn read_integer(&mut self, width: usize) -> Result<(bool, u64), ScanFail> {
        while let Some(c) = self.peek() {
            if is_space(c) {
                self.pos += 1;
            } else {
                break;
            }
        }
        if self.peek().is_none() {
            return Err(ScanFail::Eof);
        }
        let mut width = width;
        let mut neg = false;
        let mut digits = 0usize;
        let mut value: u64 = 0;
        let mut first = true;
        while width > 0 {
            let c = match self.peek() {
                Some(c) => c,
                None => break,
            };
            if first && (c == b'+' || c == b'-') {
                neg = c == b'-';
                self.pos += 1;
            } else if is_digit(c) {
                value = value.wrapping_mul(10).wrapping_add((c - b'0') as u64);
                digits += 1;
                self.pos += 1;
            } else {
                break;
            }
            first = false;
            width -= 1;
        }
        if digits == 0 {
            return Err(ScanFail::Match);
        }
        Ok((neg, value))
    }

    /// Literal im Formatstring: muss genau übereinstimmen (kein Leerraum-Überspringen).
    pub fn expect(&mut self, c: u8) -> Result<(), ScanFail> {
        match self.peek() {
            Some(x) if x == c => {
                self.pos += 1;
                Ok(())
            }
            Some(_) => Err(ScanFail::Match),
            None => Err(ScanFail::Eof),
        }
    }

    /// `%c`: ein beliebiges Zeichen (ohne Leerraum-Überspringen).
    pub fn read_char(&mut self) -> Result<u8, ScanFail> {
        match self.peek() {
            Some(c) => {
                self.pos += 1;
                Ok(c)
            }
            None => Err(ScanFail::Eof),
        }
    }
}

/// `strtoul(s, &endptr, 10)`: (Wert, Anzahl verbrauchter Bytes).
/// Überlauf liefert ULONG_MAX (64 Bit); ohne Ziffern: (0, 0).
pub fn strtoul10(s: &[u8]) -> (u64, usize) {
    let s = cstr(s);
    let mut i = 0usize;
    while i < s.len() && is_space(s[i]) {
        i += 1;
    }
    let mut neg = false;
    if i < s.len() && (s[i] == b'+' || s[i] == b'-') {
        neg = s[i] == b'-';
        i += 1;
    }
    let ds = i;
    let mut value: u64 = 0;
    let mut overflow = false;
    while i < s.len() && is_digit(s[i]) {
        let d = (s[i] - b'0') as u64;
        match value.checked_mul(10).and_then(|v| v.checked_add(d)) {
            Some(v) => value = v,
            None => overflow = true,
        }
        i += 1;
    }
    if i == ds {
        return (0, 0);
    }
    if overflow {
        return (u64::MAX, i);
    }
    (if neg { value.wrapping_neg() } else { value }, i)
}
