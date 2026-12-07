// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! Gelände (Terrain): Raster, Kacheln, Cache, Schnitte, Weltdatei.
#![forbid(unsafe_code)]

pub mod buffer;
pub mod dda;
pub mod height_matrix;
pub mod intersection;
pub mod libcxx_sort;
pub mod map;
pub mod projection;
pub mod scan_line;
pub mod settings;
pub mod tile;
pub mod tile_cache;
pub mod types;
pub mod worldfile;
