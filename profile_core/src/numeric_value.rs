// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Profile/NumericValue.cpp

use crate::cstr::at;
use crate::number_parser::{parse_double, parse_int, parse_unsigned};
use crate::profile_map::ProfileMap;

/// sprintf("%f", value) in den char[50] des Originals (Werte mit Betrag >= 1e30 wären dort ein Pufferüberlauf)
pub fn format_f(value: f64) -> Vec<u8> {
    if value.is_nan() {
        // Zielplattform Android (bionic): printf("%f") schreibt "-nan" bei gesetztem Vorzeichenbit
        // (Apple-libc schreibt immer "nan"; am Mac wird das im Generator ausgespart)
        return if value.is_sign_negative() { b"-nan".to_vec() } else { b"nan".to_vec() };
    }
    if value.is_infinite() {
        return if value < 0.0 { b"-inf".to_vec() } else { b"inf".to_vec() };
    }
    format!("{:.6}", value).into_bytes()
}

impl ProfileMap {
    pub fn get_int(&self, key: &[u8]) -> Option<i32> {
        let s = self.get(key)?;
        let (tmp, end) = parse_int(s, 0);
        if end == 0 { None } else { Some(tmp) }
    }

    pub fn get_short(&self, key: &[u8]) -> Option<i16> {
        let s = self.get(key)?;
        let (tmp, end) = parse_int(s, 0);
        if end == 0 { None } else { Some(tmp as i16) }
    }

    pub fn get_bool(&self, key: &[u8]) -> Option<bool> {
        let s = self.get(key)?;
        Some(at(s, 0) != b'0')
    }

    pub fn get_unsigned(&self, key: &[u8]) -> Option<u32> {
        let s = self.get(key)?;
        let (tmp, end) = parse_unsigned(s, 0);
        if end == 0 { None } else { Some(tmp) }
    }

    pub fn get_u16(&self, key: &[u8]) -> Option<u16> {
        let v = self.get_unsigned(key)?;
        if v >= 0x10000 { None } else { Some(v as u16) }
    }

    pub fn get_u8(&self, key: &[u8]) -> Option<u8> {
        let v = self.get_unsigned(key)?;
        if v >= 0x100 { None } else { Some(v as u8) }
    }

    pub fn get_double(&self, key: &[u8]) -> Option<f64> {
        let s = self.get(key)?;
        let (tmp, end) = parse_double(s);
        if end == 0 { None } else { Some(tmp) }
    }

    pub fn set_int(&mut self, key: &[u8], value: i32) {
        self.set(key, value.to_string().as_bytes());
    }

    pub fn set_long(&mut self, key: &[u8], value: i64) {
        self.set(key, value.to_string().as_bytes());
    }

    pub fn set_unsigned(&mut self, key: &[u8], value: u32) {
        self.set(key, value.to_string().as_bytes());
    }

    pub fn set_double(&mut self, key: &[u8], value: f64) {
        self.set(key, &format_f(value));
    }
}
