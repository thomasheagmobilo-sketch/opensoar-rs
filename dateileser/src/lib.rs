#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Dateileser (Welle k2): src/XML, src/Waypoint, src/Airspace/AirspaceParser, src/Task.
//! Alle Texte sind Bytes (`Vec<u8>`/`&[u8]`), C-Strings enden am ersten NUL-Byte (oder am Slice-Ende).

pub mod cfmt;
pub mod treiber;
pub mod xml;

#[cfg(test)]
mod gegenprobe_ci { #[test] fn absichtlich_rot() { assert_eq!(1, 2); } }
