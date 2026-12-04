// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! io/CSVLine.cpp: kommagetrennte Felder mit strtod/strtol/strtoul-Semantik.

use crate::c_parse::{strtod, strtol, strtoul};

pub struct CsvLine {
    pub buf: Vec<u8>,
    pub data: usize,
    pub end: usize,
}

impl CsvLine {
    /// `line` ohne abschließendes NUL (Zeichen ab dem ersten NUL gehören nicht zur Zeile).
    pub fn new(line: &[u8]) -> Self {
        let len = line.iter().position(|&c| c == 0).unwrap_or(line.len());
        Self { buf: line[..len].to_vec(), data: 0, end: len }
    }

    fn at(&self, i: usize) -> u8 {
        if i < self.buf.len() { self.buf[i] } else { 0 }
    }

    pub fn rest(&self) -> &[u8] {
        &self.buf[self.data..self.end.max(self.data)]
    }

    pub fn is_empty(&self) -> bool {
        self.data >= self.end
    }

    pub fn read_view(&mut self) -> Vec<u8> {
        let sep = (self.data..self.end).find(|&i| self.buf[i] == b',');
        let s = self.data;
        let length;
        match sep {
            Some(p) => {
                length = p - self.data;
                self.data = p + 1;
            }
            None => {
                length = self.end - self.data;
                self.data = self.end;
            }
        }
        self.buf[s..s + length].to_vec()
    }

    pub fn skip(&mut self) {
        self.read_view();
    }

    pub fn skip_n(&mut self, n: u32) {
        for _ in 0..n {
            self.skip();
        }
    }

    pub fn read_first_char(&mut self) -> u8 {
        let s = self.read_view();
        if s.is_empty() { 0 } else { s[0] }
    }

    pub fn read_one_char(&mut self) -> u8 {
        let s = self.read_view();
        if s.len() == 1 { s[0] } else { 0 }
    }

    /// Read(char *dest, size): auf size-1 Zeichen gekürzt (ohne NUL zurück).
    pub fn read_str(&mut self, size: usize) -> Vec<u8> {
        let mut s = self.read_view();
        if s.len() >= size {
            s.truncate(size - 1);
        }
        s
    }

    pub fn read_compare(&mut self, value: &[u8]) -> bool {
        self.read_view() == value
    }

    /// Gemeinsame Nachbehandlung von endptr; None = Feld verworfen (false).
    fn after(&mut self, endptr: usize, start: usize) -> Option<bool> {
        let success = endptr > start;
        if endptr >= self.end {
            self.data = self.end;
        } else if self.at(endptr) == b',' {
            self.data = endptr + 1;
        } else {
            self.data = endptr;
            self.skip();
            return None;
        }
        Some(success)
    }

    pub fn read_checked_f64(&mut self, value_r: &mut f64) -> bool {
        let (value, endptr) = strtod(&self.buf, self.data);
        let start = self.data;
        match self.after(endptr, start) {
            Some(true) => {
                *value_r = value;
                true
            }
            _ => false,
        }
    }

    pub fn read_checked_long(&mut self, value_r: &mut i64) -> bool {
        let (value, endptr) = strtol(&self.buf, self.data, 10);
        let start = self.data;
        match self.after(endptr, start) {
            Some(true) => {
                *value_r = value;
                true
            }
            _ => false,
        }
    }

    pub fn read_checked_ulong(&mut self, value_r: &mut u64) -> bool {
        let (value, endptr) = strtoul(&self.buf, self.data, 10);
        let start = self.data;
        match self.after(endptr, start) {
            Some(true) => {
                *value_r = value;
                true
            }
            _ => false,
        }
    }

    pub fn read_checked_u32(&mut self, value_r: &mut u32) -> bool {
        let mut l = 0u64;
        if !self.read_checked_ulong(&mut l) {
            return false;
        }
        *value_r = l as u32;
        true
    }

    pub fn read_hex_checked(&mut self, value_r: &mut u32) -> bool {
        let (value, endptr) = strtoul(&self.buf, self.data, 16);
        let start = self.data;
        match self.after(endptr, start) {
            Some(true) => {
                *value_r = value as u32;
                true
            }
            _ => false,
        }
    }

    pub fn read_checked_compare(&mut self, value_r: &mut f64, string: &[u8]) -> bool {
        let mut value = 0.0;
        if self.read_checked_f64(&mut value) {
            if self.read_compare(string) {
                *value_r = value;
                true
            } else {
                false
            }
        } else {
            self.skip();
            false
        }
    }

    pub fn read_long(&mut self, default_value: i64) -> i64 {
        let mut v = default_value;
        self.read_checked_long(&mut v);
        v
    }

    pub fn read_int(&mut self, default_value: i32) -> i32 {
        self.read_long(default_value as i64) as i32
    }

    pub fn read_bool(&mut self, default_value: bool) -> bool {
        self.read_long(default_value as i64) != 0
    }

    pub fn read_double(&mut self, default_value: f64) -> f64 {
        let mut v = default_value;
        self.read_checked_f64(&mut v);
        v
    }

    pub fn read_hex(&mut self, default_value: u32) -> u32 {
        let (mut value, endptr) = strtoul(&self.buf, self.data, 16);
        if endptr == self.data {
            value = default_value as u64;
        }
        if endptr >= self.end {
            self.data = self.end;
            value as u32
        } else if self.at(endptr) == b',' {
            self.data = endptr + 1;
            value as u32
        } else {
            self.data = endptr;
            self.skip();
            default_value
        }
    }
}
