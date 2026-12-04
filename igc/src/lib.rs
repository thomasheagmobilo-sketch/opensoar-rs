#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Crate `igc`: Übersetzung von `src/IGC` (Parser, Writer, Generator,
//! G-Record) und `Logger/GRecord.cpp`, `Logger/LoggerEPE.cpp`.

pub mod cscan;
pub mod g_record;
pub mod generator;
pub mod igc_declaration;
pub mod igc_extensions;
pub mod igc_fix;
pub mod igc_header;
pub mod igc_parser;
pub mod igc_string;
pub mod igc_writer;
pub mod logger_epe;
pub mod md5;

pub use g_record::GRecord;
pub use igc_declaration::{IgcDeclarationHeader, IgcDeclarationTurnpoint};
pub use igc_extensions::{IgcExtension, IgcExtensions};
pub use igc_fix::{FixQuality, GpsStateIgc, IgcFix, NmeaInfoIgc};
pub use igc_header::IgcHeader;
pub use igc_writer::IgcWriter;
