// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
#![forbid(unsafe_code)]
//! Welle k23: InfoBoxes/Data.cpp, Format.cpp, Units.cpp (InfoBoxData) und die Rechen-/Textteile der Content-Dateien.
//! Weggelassen (siehe berichte/k23.md): Fenster, Dialoge, Panels, Zeichnen, BestRoute/Neighbour/Factory/Type,
//! Fremddienst-Zweige und weitere gesperrte Teile (siehe AGENTS.md).
pub mod data;
pub mod content;
pub mod layout;
pub mod page_settings;
pub mod infobox_settings;
pub mod map_settings;
pub mod ui_settings;
pub mod pages;
