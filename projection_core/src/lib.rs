#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! Kartenprojektion (src/Projection/*) und Pixel-Typen (src/ui/dim/*), Welle karte1.

pub mod dim;
pub mod layout;
pub mod projection;
pub mod window_projection;
pub mod map_window_projection;
pub mod chart_projection;
pub mod compare_projection;

pub use dim::*;
pub use projection::Projection;
pub use window_projection::WindowProjection;
pub use map_window_projection::MapWindowProjection;
pub use chart_projection::ChartProjection;
pub use compare_projection::CompareProjection;
