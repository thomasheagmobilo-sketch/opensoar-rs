// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
#![forbid(unsafe_code)]
//! Welle k6: src/Formatter vollständig (src/Units liegt in basis_core, Differenzmodul k6_units).
//! Alle Formatter erzeugen die Ausgabe über `cfmt` (printf-Nachbau), nie über ungeprüftes `format!`.
pub mod airspace_fmt;
pub mod airspace_names;
pub mod angle_fmt;
pub mod byte_size;
pub mod cfmt;
pub mod geo_point;
pub mod glide_ratio;
pub mod hex_color;
pub mod igc_filename;
pub mod local_time;
pub mod nmea_fmt;
pub mod time_fmt;
pub mod units_fmt;
pub mod user_units;
