#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! Kartenzeichner (Welle karte2): LabelBlock, TextInBox, WindArrowLook, WindArrowRenderer.
//! Alle Renderer sind generisch über `canvas_core::Canvas` (und `GlApi` für die GL-Zustandsaufrufe).

pub mod best_cruise_arrow_renderer;
pub mod color_ramp;
pub mod aircraft_renderer;
pub mod final_glide_bar_renderer;
pub mod vario_bar_renderer;
pub mod compass_renderer;
pub mod icon;
pub mod label_block;
pub mod map_scale_renderer;
pub mod task_look;
pub mod track_line_renderer;
pub mod trail_look;
pub mod trail_renderer;
pub mod text_in_box;
pub mod wind_arrow_look;
pub mod wind_arrow_renderer;
