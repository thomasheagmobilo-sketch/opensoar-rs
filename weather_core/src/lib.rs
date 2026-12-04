#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Kern des Wetters (src/Weather): METAR/ParsedMETAR/TAF, METARParser, NOAAStore (nur Datenhaltung),
//! NOAAFormatter, Rasp/RaspStyle, Rasp/RaspStore, Rasp/Configured sowie die dafür nötigen Teile von
//! util/StaticString und Formatter/Units|UserUnits.
//! Texte sind Bytes (`&[u8]`/`Vec<u8>`); C-Strings enden am ersten NUL-Byte. Die Sprache ist wie die App
//! ohne Übersetzungskatalog: `_()`/gettext liefern den Originaltext.
//! NICHT in dieser Welle: NOAADownloader, NOAAUpdater, NOAAGlue, RaspCache, RaspRenderer, PCMet,
//! WeatherUIState und Fremddienst-Teile, siehe Auftrag).

pub mod formatter_units;
pub mod metar;
pub mod metar_parser;
pub mod noaa_formatter;
pub mod noaa_store;
pub mod rasp_store;
pub mod rasp_style;
pub mod static_string;
pub mod zip_archive;
