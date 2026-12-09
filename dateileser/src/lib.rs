#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Dateileser (Welle k2): src/XML, src/Waypoint, src/Airspace/AirspaceParser, src/Task.
//! Alle Texte sind Bytes (`Vec<u8>`/`&[u8]`), C-Strings enden am ersten NUL-Byte (oder am Slice-Ende).

pub mod cfmt;
pub mod file_cache;
pub mod file_io;
pub mod file_mapping;
pub mod file_transaction;
pub mod treiber;
pub mod xml;
