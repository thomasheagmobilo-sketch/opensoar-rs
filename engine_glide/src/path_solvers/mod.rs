// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

pub mod dijkstra;
pub mod key_hash;
pub mod nav_dijkstra;
pub mod scan_task_point;
pub mod solver_result;

pub use dijkstra::{Dijkstra, Edge};
pub use key_hash::{KeyBuildHasher, KeyHasher};
pub use nav_dijkstra::{NavDijkstra, NavDijkstraHooks};
pub use scan_task_point::ScanTaskPoint;
pub use solver_result::SolverResult;

pub const DIJKSTRA_MINMAX_OFFSET: u32 = 134217727;
