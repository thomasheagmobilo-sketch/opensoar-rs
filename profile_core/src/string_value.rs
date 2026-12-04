// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Profile/StringValue.cpp

use crate::profile_map::ProfileMap;
use crate::truncate_string::copy_truncate_string;
use crate::utf8::validate_utf8_cstr;

impl ProfileMap {
    /// Get(key, std::span<char> value): `value.len() >= 1` (wie im Original).
    /// Fehlender Schlüssel: value[0] = 0, false. Ungültiges UTF-8: false, Puffer unverändert.
    pub fn get_buf(&self, key: &[u8], value: &mut [u8]) -> bool {
        let src = match self.get(key) {
            None => {
                value[0] = 0;
                return false;
            }
            Some(s) => s,
        };
        if !validate_utf8_cstr(src) {
            return false;
        }
        copy_truncate_string(value, src);
        true
    }
}
