// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

pub mod aircraft;
pub mod trace_history;

pub use aircraft::{AircraftState, AltitudeState, SpeedState, VarioState};
pub use trace_history::{MoreData, TraceHistory, TraceVariableHistory, Validity};
