#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! Welle k9: `src/Operation` (Fortschritts-/Abbruchumgebungen) und `src/Monitor`
//! (Überwachungslogik; UI-Aktionen als aufgezeichnete Ereignisse).

pub mod operation;
pub mod console_operation;
pub mod monitor;
