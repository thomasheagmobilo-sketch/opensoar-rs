#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Task-Datei-Leser (Welle k2d): Polyline, XCTrack, tsk, cup, igc.

pub mod csv;
pub mod cup;
pub mod fehler;
pub mod igc;
pub mod json;
pub mod polyline;
pub mod taskfile;
pub mod tsk;
pub mod xctrack;
