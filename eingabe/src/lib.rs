#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! k21: Eingabe-Logik ohne Oberfläche: .xci-Leser, Modi/Tasten/Menüs, Namenssuche, Standardtabelle,
//! Ereignis-Warteschlange und der Zeilenteiler der Geräte-Schnittstellen.

pub mod buffered_reader;
pub mod input_config;
pub mod input_defaults;
pub mod input_keys;
pub mod input_lookup;
pub mod input_parser;
pub mod input_queue;
pub mod line_splitter;
pub mod menu;
pub mod menu_data;
pub mod tabellen;
pub mod input_events;
pub mod task_event_observer;
pub mod aktionen;
pub mod karte;
