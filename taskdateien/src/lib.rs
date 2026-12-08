#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Task-Datei-Leser (Welle k2d): Polyline, XCTrack, tsk, cup, igc.

pub mod csv;
pub mod cup;
pub mod default_task;
pub mod fehler;
pub mod igc;
pub mod json;
pub mod polyline;
pub mod task_store;
pub mod taskfile;
pub mod tsk;
pub mod tsk_schreiber;
pub mod type_strings;
pub mod validation_strings;
pub mod xctrack;
