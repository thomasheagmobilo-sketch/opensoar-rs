// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

pub mod graham_scan;
pub mod polygon_interior;

pub use graham_scan::prune_interior;
pub use polygon_interior::{polygon_interior_flat, polygon_interior_geo};
