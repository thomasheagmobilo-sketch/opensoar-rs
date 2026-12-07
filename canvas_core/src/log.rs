// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! Gemeinsamer Aufzeichnungsstrom (Canvas-Befehle und GL-Aufrufe in Aufrufreihenfolge), Format wie ref/rec/rec/Rec.hpp:
//! Befehle mit " | " getrennt, Farben RRGGBBAA (Großbuchstaben, abgeschnittene Exportwerte), Gleitkomma als Hex-Bits,
//! Text als UTF-8-Hex ("-" bei leerem Text).

use std::cell::RefCell;
use std::rc::Rc;

pub type Log = Rc<RefCell<String>>;

pub fn new_log() -> Log {
    Rc::new(RefCell::new(String::new()))
}

pub fn emit(log: &Log, cmd: &str) {
    let mut l = log.borrow_mut();
    if !l.is_empty() {
        l.push_str(" | ");
    }
    l.push_str(cmd);
}

pub fn hex_bytes(s: &str) -> String {
    if s.is_empty() {
        return "-".to_string();
    }
    s.bytes().map(|b| format!("{:02x}", b)).collect()
}

pub fn hex_d(d: f64) -> String {
    format!("{:016x}", d.to_bits())
}

pub fn hex_f(d: f32) -> String {
    format!("{:08x}", d.to_bits())
}

pub fn hex4(v: u32) -> String {
    format!("{:04X}", v)
}
