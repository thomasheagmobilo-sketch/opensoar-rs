#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Tracking (SkyLines, LiveTrack24) ohne Netzwerk-Ein-/Ausgabe.

pub mod assemble;
pub mod client;
pub mod cloud;
pub mod export_import;
pub mod glue;
pub mod key;
pub mod livetrack24;
pub mod protocol;
pub mod queue;
pub mod server;
