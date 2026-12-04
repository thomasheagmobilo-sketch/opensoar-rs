#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

pub mod glide_solvers;
pub mod navigation;
pub mod path_solvers;
pub mod task_solution;
pub mod thermal_band;
pub mod util;

pub use glide_solvers::{
    GlidePolar, GlideResult, GlideSettings, GlideState, MacCready, PolarCoefficients,
};
pub use navigation::aircraft::{AircraftState, AltitudeState, SpeedState, VarioState};
pub use path_solvers::{Dijkstra, NavDijkstra, ScanTaskPoint, SolverResult, DIJKSTRA_MINMAX_OFFSET};
pub use thermal_band::{
    ThermalBand, ThermalEncounterBand, ThermalEncounterCollection, ThermalSlice,
};
pub use util::{angle_to_gradient, gradient_valid, AircraftStateFilter, TOLERANCE_ISOLINE_CROSSING};

/// Sekunden; entspricht C++ `FloatDuration = std::chrono::duration<double>`.
pub type FloatDuration = f64;
