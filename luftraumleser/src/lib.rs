#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Crate luftraumleser (Welle k2c): Airspace/AirspaceParser (OpenAir und TNP), Airspace/ActivePredicate,
//! Airspace/AirspaceVisibility (ohne UI) samt den dafür gebrauchten Hilfen util/StringParser.hxx,
//! io/StringConverter, RadioFrequency::Parse und util/DecimalParser.

pub mod airspace_glue;
pub mod airspace_parser;
pub mod airspace_warning_copy;
pub mod predicates;
pub mod radio_parse;
pub mod string_converter;
pub mod string_parser;
