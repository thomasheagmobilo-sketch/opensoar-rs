// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

pub mod point;
#[allow(clippy::module_inception)] // Dateistruktur 1:1 zu C++
pub mod trace;
pub mod vector;

pub use point::TracePoint;
pub use trace::Trace;
pub use vector::{TracePointVector, TracePointerVector};
