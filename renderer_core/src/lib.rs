#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! Kartenzeichner (Welle karte2): LabelBlock, TextInBox, WindArrowLook, WindArrowRenderer.
//! Alle Renderer sind generisch über `canvas_core::Canvas` (und `GlApi` für die GL-Zustandsaufrufe).

pub mod label_block;
pub mod text_in_box;
pub mod wind_arrow_look;
pub mod wind_arrow_renderer;
