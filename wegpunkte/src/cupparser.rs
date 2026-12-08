// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Waypoint/CupParser.cpp

use crate::bytes::{split, strip_left, strip_right};

/// CupNextColumn(std::string_view &line)
pub fn cup_next_column<'a>(line: &mut &'a [u8]) -> &'a [u8] {
    *line = strip_left(line);
    let l: &'a [u8] = line;
    if l.starts_with(b"\"") {
        let l = &l[1..];
        *line = l;
        let (mut value, rest1) = split(l, b'"');
        let (more, rest2) = split(rest1, b',');
        if let Some(another_quote) = more.iter().rposition(|&c| c == b'"') {
            // Syntaxfehler, aber XCSoar hat es unterstützt: bis zum letzten Anführungszeichen von "more"
            let start = (more.as_ptr() as usize) - (l.as_ptr() as usize);
            value = &l[..start + another_quote];
        }
        *line = rest2;
        value
    } else {
        let (value, rest) = split(l, b',');
        *line = rest;
        strip_right(value)
    }
}

/// CupSplitColumns(line, columns)
pub fn cup_split_columns<'a>(line: &'a [u8], columns: &mut [&'a [u8]]) {
    let mut line = line;
    for c in columns.iter_mut() {
        *c = cup_next_column(&mut line);
    }
}
