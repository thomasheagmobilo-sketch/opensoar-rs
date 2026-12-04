// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! io/KeyValueFileReader.cpp und io/KeyValueFileWriter.cpp.

use crate::cstr::{c_str, string_find_char};
use crate::line_reader::BufferedReader;

pub struct KeyValuePair {
    pub key: Vec<u8>,
    pub value: Vec<u8>,
}

/// trim(): führende und abschließende Leerzeichen (nur ' ') entfernen
fn trim(t: &[u8]) -> &[u8] {
    let mut s = 0;
    while s < t.len() && t[s] == b' ' {
        s += 1;
    }
    let mut e = t.len();
    while e > s && t[e - 1] == b' ' {
        e -= 1;
    }
    &t[s..e]
}

pub struct KeyValueFileReader<'r, 'a> {
    reader: &'r mut BufferedReader<'a>,
}

impl<'r, 'a> KeyValueFileReader<'r, 'a> {
    pub fn new(reader: &'r mut BufferedReader<'a>) -> Self {
        KeyValueFileReader { reader }
    }

    /// KeyValueFileReader::Read(pair, split_character); `split_character` darf nicht NUL sein
    pub fn read(&mut self, split_character: u8) -> Option<KeyValuePair> {
        while let Some(raw) = self.reader.read_line() {
            let line = c_str(&raw);
            if line.is_empty() || line[0] == b'#' {
                continue;
            }
            let p = match string_find_char(line, split_character) {
                None | Some(0) => continue,
                Some(p) => p,
            };
            let key = &line[..p];
            let mut value = &line[p + 1..];
            if value.first() == Some(&b'"') {
                value = &value[1..];
                match value.iter().position(|&c| c == b'"') {
                    None => continue,
                    Some(q) => value = &value[..q],
                }
            }
            return Some(KeyValuePair { key: trim(key).to_vec(), value: trim(value).to_vec() });
        }
        None
    }
}

/// KeyValueFileWriter::Write(key, value): hängt `key="value"\n` an `out`.
/// Enthält der Wert \r, \n oder ", wird "" geschrieben. Key und Wert gelten als C-Strings.
pub fn kv_write(out: &mut Vec<u8>, key: &[u8], value: &[u8]) {
    let value = c_str(value);
    let value: &[u8] = if value.iter().any(|&c| c == b'\r' || c == b'\n' || c == b'"') { b"" } else { value };
    out.extend_from_slice(c_str(key));
    out.extend_from_slice(b"=\"");
    out.extend_from_slice(value);
    out.extend_from_slice(b"\"\n");
}
