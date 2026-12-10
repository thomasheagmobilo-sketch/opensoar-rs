#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! src/FLARM (Welle k5): Id, Color, Traffic/List-Ergänzungen, Error-Texte, Calculations, Computer, Details, Global,
//! FlarmNet (Record/Database/Reader), NameDatabase/NameFile, TrafficDatabases, Friends, FlarmProfile.
//! Die Datensätze FlarmTraffic/TrafficList/FlarmData liegen weiter in `nmea::flarm` (dort vom Parser genutzt).
//! Textdaten sind Bytes; C-Strings enden am ersten NUL.

pub mod calculations;
pub mod color;
pub mod computer;
pub mod details;
pub mod error;
pub mod flarmnet;
pub mod friends;
pub mod global;
pub mod id;
pub mod list;
pub mod name_database;
pub mod name_file;
pub mod profile;
pub mod traffic;
pub mod traffic_databases;
