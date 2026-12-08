#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! src/Waypoint (ohne *Glue): Wegpunktdateien lesen und schreiben, Filter, Listen, zuletzt benutzt.

pub mod buffered_reader;
pub mod file_output_stream;
pub mod file_reader;
pub mod home_glue;
pub mod inflate;
pub mod map_file;
pub mod settings;
pub mod waypoint_glue;
pub mod progress_reader;
pub mod zzip;
pub mod io_error;
pub mod bytes;
pub mod compegps;
pub mod csv;
pub mod cupparser;
pub mod cupwriter;
pub mod details;
pub mod filter;
pub mod lastused;
pub mod list;
pub mod reader;
pub mod fs;
pub mod ozi;
pub mod factory;
pub mod reader_base;
pub mod winpilot;
pub mod zander;
pub mod seeyou;
pub mod string_converter;
