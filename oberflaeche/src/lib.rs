#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! k24: Language/MOFile + Language/Table, Repository/Parser + FileRepository + AvailableFile + FileType,
//! UIUtil/GestureManager + TrackingGestureManager + KineticManager, BallastDumpManager, Markers/Markers.
//! Zeit ist immer Eingabe (Nanosekunden einer steady_clock), nie die Systemzeit.
//! NICHT portiert: Fenster, Dialoge, Threads, LogError (Markers schreibt bei Fehler nichts weiter).
//! Polar/PolarFileGlue liegt schon in basis_core::polar::file_glue (Treiber drv_basis_core).

pub mod ballast_dump_manager;
pub mod file_repository;
pub mod gesture_manager;
pub mod kinetic_manager;
pub mod language_table;
pub mod markers;
pub mod mo_file;
