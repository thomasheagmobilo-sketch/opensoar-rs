// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

pub mod origin;
pub mod radio_frequency;
pub mod runway;
pub mod task_adapter;
#[allow(clippy::module_inception)] // Dateistruktur 1:1 zu C++
pub mod waypoint;
pub mod waypoints;

pub use origin::WaypointOrigin;
pub use radio_frequency::RadioFrequency;
pub use runway::Runway;
pub use waypoint::{Waypoint, WaypointFlags, WaypointPtr, WaypointType};
pub use task_adapter::WaypointsAdapter;
pub use waypoints::Waypoints;
