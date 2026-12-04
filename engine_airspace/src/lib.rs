#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

pub mod abstract_airspace;
pub mod activity;
pub mod aircraft_performance;
pub mod airspace;
pub mod airspaces;
pub mod airspaces_terrain;
pub mod altitude;
pub mod class;
pub mod intercept_solution;
pub mod intersect_sort;
pub mod minimum;
pub mod predicate;
pub mod radio_frequency;
pub mod serial;
pub mod soonest;
pub mod sorter;
pub mod tristate;
pub mod visitor;
pub mod warning;
pub mod warning_config;
pub mod warning_manager;

pub use abstract_airspace::{AbstractAirspace, AirspaceIntersectionVector, Shape};
pub use activity::AirspaceActivity;
pub use aircraft_performance::AirspaceAircraftPerformance;
pub use airspace::{Airspace, AirspacePtr};
pub use airspaces::Airspaces;
pub use altitude::AirspaceAltitude;
pub use class::AirspaceClass;
pub use intercept_solution::AirspaceInterceptSolution;
pub use radio_frequency::RadioFrequency;
pub use serial::Serial;
pub use tristate::TriState;
pub use airspaces_terrain::{RasterTerrain, TerrainHeight};
pub use warning::{AirspaceWarning, WarningState};
pub use warning_config::AirspaceWarningConfig;
pub use warning_manager::AirspaceWarningManager;
