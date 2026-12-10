#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! Zeichenschicht der Karte (Welle karte2): Farbe, Stift, Pinsel, Schriftmetrik, `trait Canvas` und eine
//! aufzeichnende Canvas (`RecordingCanvas`), dazu ein kleiner GL-Zustands-Recorder (`RecordingGl`).
//! Zeilenformat des Aufzeichnungsstroms: siehe `log`.

pub mod canvas;
pub mod color;
pub mod font_metric;
pub mod gl;
pub mod log;
pub mod pen_brush;

pub use canvas::{Canvas, RecordingCanvas};
pub use color::{Color, dark_color, light_color};
pub use font_metric::Font;
pub use gl::{GlApi, RecordingGl, ScopeAlphaBlend};
pub use log::{Log, emit, new_log};
pub use pen_brush::{Brush, Pen, PenStyle};
