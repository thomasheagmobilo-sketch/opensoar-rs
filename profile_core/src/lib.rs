#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Kern des Profils (src/Profile: ProfileMap, Map, NumericValue, StringValue, GeoValue, PathValue, File,
//! ProfileMap-Funktionen) mit io/KeyValueFileReader|Writer und den dafür nötigen util-Teilen.
//! Alle Texte sind Bytes (`Vec<u8>`/`&[u8]`), C-Strings enden am ersten NUL-Byte (oder am Ende des Slices).

pub mod cstr;
pub mod file;
pub mod geo_value;
pub mod key_value_file;
pub mod line_reader;
pub mod local_path;
pub mod number_parser;
pub mod numeric_value;
pub mod path_value;
pub mod profile_current;
pub mod profile_map;
pub mod string_value;
pub mod truncate_string;
pub mod utf8;

pub use profile_map::ProfileMap;
