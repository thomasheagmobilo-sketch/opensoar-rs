// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Profile/PathValue.cpp

use crate::cstr::{at, c_str, string_find_last};
use crate::local_path::{contract_local_path, expand_local_path, path_get_base};
use crate::profile_map::ProfileMap;

/// MAX_PATH aus <windef.h> (src/unix/windef.h)
pub const MAX_PATH: usize = 4096;

impl ProfileMap {
    /// GetPath: None = nullptr (fehlt, ungültiges UTF-8 oder leer)
    pub fn get_path(&self, key: &[u8]) -> Option<Vec<u8>> {
        let mut buffer = vec![0u8; MAX_PATH];
        if !self.get_buf(key, &mut buffer) {
            return None;
        }
        if at(&buffer, 0) == 0 {
            return None;
        }
        Some(expand_local_path(c_str(&buffer)))
    }

    /// GetPathIsEqual(key, Path value); `value` None = nullptr-Pfad
    pub fn get_path_is_equal(&self, key: &[u8], value: Option<&[u8]>) -> bool {
        let saved = match self.get_path(key) {
            None => return false,
            Some(s) => s,
        };
        match value {
            None => false,
            Some(v) => saved.as_slice() == c_str(v),
        }
    }

    /// GetPathBase: Basisname hinter dem letzten '\' und dann dem letzten '/'; None = nullptr
    pub fn get_path_base(&self, key: &[u8]) -> Option<Vec<u8>> {
        let path = c_str(self.get(key)?);
        let p = match string_find_last(path, b'\\') {
            Some(i) => &path[i + 1..],
            None => path,
        };
        path_get_base(p)
    }

    /// SetPath(key, Path value); `None` = nullptr-Pfad
    pub fn set_path(&mut self, key: &[u8], value: Option<&[u8]>) {
        match value {
            Some(v) if !c_str(v).is_empty() => {
                let contracted = contract_local_path(v);
                match contracted {
                    Some(c) => self.set(key, &c),
                    None => self.set(key, c_str(v)),
                }
            }
            _ => self.set(key, b""),
        }
    }
}
