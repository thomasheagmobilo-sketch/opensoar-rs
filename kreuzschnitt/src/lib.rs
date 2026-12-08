// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! Vertikalschnitt (CrossSection) von Luftraum und Gelände: CrossSectionRenderer, AirspaceXSRenderer,
//! TerrainXSRenderer samt der dafür nötigen Look-/Settings-/ChartRenderer-Teile. Ohne CrossSectionWidget/-Window (UI).
//! Eigenes Crate, damit renderer_core keine Abhängigkeit auf computer/engine_airspace bekommt (Zyklusgefahr).
#![forbid(unsafe_code)]

pub mod aircraft_state;
pub mod airspace_preview;
pub mod airspace_xs;
pub mod chart_renderer;
pub mod cross_section;
pub mod look;
pub mod settings;
pub mod terrain_xs;
