// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! `io/LineReader.hpp` (`NLineReader`): liefert die nächste Zeile ohne Zeilenende oder `None` am Ende.

use profile_core::line_reader::BufferedReader;

pub trait LineReader {
    /// `NLineReader::ReadLine`: `None` = nullptr.
    fn read_line(&mut self) -> Option<Vec<u8>>;
}

impl LineReader for BufferedReader<'_> {
    fn read_line(&mut self) -> Option<Vec<u8>> {
        BufferedReader::read_line(self)
    }
}

/// Bytes bis vor das erste NUL (der C-Aufrufer sieht nur diesen Teil der Zeile).
pub fn cstr(line: &[u8]) -> &[u8] {
    let n = line.iter().position(|&c| c == 0).unwrap_or(line.len());
    &line[..n]
}
