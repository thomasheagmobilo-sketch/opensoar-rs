// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! Topographie (src/Topography ohne Darstellung) samt dem benötigten Teil von MapServer-shapelib.
#![forbid(unsafe_code)]

pub mod bits;
pub mod convert;
pub mod index;
pub mod mapprimitive;
pub mod mapsearch;
pub mod mapshape;
pub mod mapstring;
pub mod maptree;
pub mod mapxbase;
pub mod shape_file;
pub mod strto;
pub mod topography_file;
pub mod topography_store;
pub mod utf8;
pub mod xshape;
pub mod xshape_point;
pub mod zipdir;
