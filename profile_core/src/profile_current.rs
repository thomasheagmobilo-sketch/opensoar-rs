// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Profile/ProfileMap.cpp + Current.cpp: die globalen Funktionen Profile::Get/Set/... auf `Profile::map`
//! und `Profile::device_ports` (hier je Thread; das Original ist Einzelthread).

use crate::profile_map::ProfileMap;
use std::cell::RefCell;

thread_local! {
    /// Profile::map
    pub static MAP: RefCell<ProfileMap> = RefCell::new(ProfileMap::new());
    /// Profile::device_ports
    pub static DEVICE_PORTS: RefCell<ProfileMap> = RefCell::new(ProfileMap::new());
}

/// Profile::IsModified: map || device_ports
pub fn is_modified() -> bool {
    MAP.with_borrow(|m| m.is_modified()) || DEVICE_PORTS.with_borrow(|d| d.is_modified())
}

/// Profile::SetModified: setzt beide
pub fn set_modified(modified: bool) {
    MAP.with_borrow_mut(|m| m.set_modified(modified));
    DEVICE_PORTS.with_borrow_mut(|d| d.set_modified(modified));
}

pub fn get_or(key: &[u8], default_value: Option<&[u8]>) -> Option<Vec<u8>> {
    MAP.with_borrow(|m| m.get_or(key, default_value).map(|v| v.to_vec()))
}

pub fn get_buf(key: &[u8], value: &mut [u8]) -> bool {
    MAP.with_borrow(|m| m.get_buf(key, value))
}

pub fn set(key: &[u8], value: &[u8]) {
    MAP.with_borrow_mut(|m| m.set(key, value));
}

pub fn get_int(key: &[u8]) -> Option<i32> {
    MAP.with_borrow(|m| m.get_int(key))
}

pub fn get_short(key: &[u8]) -> Option<i16> {
    MAP.with_borrow(|m| m.get_short(key))
}

pub fn get_bool(key: &[u8]) -> Option<bool> {
    MAP.with_borrow(|m| m.get_bool(key))
}

pub fn get_unsigned(key: &[u8]) -> Option<u32> {
    MAP.with_borrow(|m| m.get_unsigned(key))
}

pub fn get_u16(key: &[u8]) -> Option<u16> {
    MAP.with_borrow(|m| m.get_u16(key))
}

pub fn get_u8(key: &[u8]) -> Option<u8> {
    MAP.with_borrow(|m| m.get_u8(key))
}

pub fn get_double(key: &[u8]) -> Option<f64> {
    MAP.with_borrow(|m| m.get_double(key))
}

pub fn get_enum(key: &[u8]) -> Option<i32> {
    get_int(key)
}

pub fn set_bool(key: &[u8], value: bool) {
    MAP.with_borrow_mut(|m| m.set_bool(key, value));
}

pub fn set_int(key: &[u8], value: i32) {
    MAP.with_borrow_mut(|m| m.set_int(key, value));
}

pub fn set_long(key: &[u8], value: i64) {
    MAP.with_borrow_mut(|m| m.set_long(key, value));
}

pub fn set_unsigned(key: &[u8], value: u32) {
    MAP.with_borrow_mut(|m| m.set_unsigned(key, value));
}

pub fn set_double(key: &[u8], value: f64) {
    MAP.with_borrow_mut(|m| m.set_double(key, value));
}

pub fn set_enum(key: &[u8], value: i32) {
    set_int(key, value);
}

pub fn exists(key: &[u8]) -> bool {
    MAP.with_borrow(|m| m.exists(key))
}

pub fn clear() {
    MAP.with_borrow_mut(|m| m.clear());
}
