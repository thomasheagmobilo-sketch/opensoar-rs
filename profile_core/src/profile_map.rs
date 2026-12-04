// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Profile/Map.hpp + Map.cpp: ProfileMap (Get/Set für String-Werte). Die Werttypen stehen in
//! numeric_value.rs, string_value.rs, geo_value.rs und path_value.rs (wie im Original).
//! Schlüssel und Werte sind Bytes. std::map<std::string,std::string> = BTreeMap<Vec<u8>,Vec<u8>>
//! (Ordnung: vorzeichenlos lexikographisch wie memcmp).
//! NICHT übersetzt: Get(FloatDuration/chrono::duration) und Set(...) (dünne Hüllen um double/unsigned),
//! Get(key, std::string_view&) (im Original nur deklariert, nie definiert).

use crate::cstr::c_str;
use std::collections::BTreeMap;

#[derive(Default, Clone, Debug)]
pub struct ProfileMap {
    pub(crate) map: BTreeMap<Vec<u8>, Vec<u8>>,
    modified: bool,
}

impl ProfileMap {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_modified(&self) -> bool {
        self.modified
    }

    pub fn set_modified(&mut self, modified: bool) {
        self.modified = modified;
    }

    pub fn clear(&mut self) {
        self.map.clear();
    }

    pub fn exists(&self, key: &[u8]) -> bool {
        self.map.contains_key(key)
    }

    pub fn remove(&mut self, key: &[u8]) {
        if self.map.remove(key).is_some() {
            self.set_modified(true);
        }
    }

    /// begin()/end(): Einträge in Map-Ordnung
    pub fn iter(&self) -> impl Iterator<Item = (&Vec<u8>, &Vec<u8>)> {
        self.map.iter()
    }

    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }

    /// Get(key, default_value): `None` entspricht nullptr
    pub fn get_or<'a>(&'a self, key: &[u8], default_value: Option<&'a [u8]>) -> Option<&'a [u8]> {
        match self.map.get(key) {
            Some(v) => Some(v.as_slice()),
            None => default_value,
        }
    }

    pub fn get(&self, key: &[u8]) -> Option<&[u8]> {
        self.get_or(key, None)
    }

    /// Set(key, const char *value): der Wert ist ein C-String (endet am ersten NUL)
    pub fn set(&mut self, key: &[u8], value: &[u8]) {
        let value = c_str(value);
        if let Some(old) = self.map.get_mut(key) {
            if old.as_slice() == value {
                return;
            }
            *old = value.to_vec();
        } else {
            self.map.insert(key.to_vec(), value.to_vec());
        }
        self.set_modified(true);
    }

    pub fn set_bool(&mut self, key: &[u8], value: bool) {
        self.set(key, if value { b"1" } else { b"0" });
    }

    /// GetEnum<T>: Get(int) und Umwandlung T(i)
    pub fn get_enum(&self, key: &[u8]) -> Option<i32> {
        self.get_int(key)
    }

    /// SetEnum<T>: Set(key, (int)value)
    pub fn set_enum(&mut self, key: &[u8], value: i32) {
        self.set_int(key, value);
    }
}
