#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Übersetzung von OpenSoar/src/Engine/Contest (Wettbewerbs-Auswertung).

pub mod contest_manager;
pub mod contest_result;
pub mod contest_statistics;
pub mod contest_trace;
pub mod contests;
pub mod settings;
pub mod solvers;

pub use contest_manager::{ContestManager, ContestTraces};
pub use contest_result::ContestResult;
pub use contest_statistics::ContestStatistics;
pub use contest_trace::{ContestTracePoint, ContestTraceVector};
pub use settings::{Contest, ContestSettings};
