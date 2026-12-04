// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

pub mod gradient;
pub mod tolerances;
pub mod aircraft_state_filter;

pub use gradient::{angle_to_gradient, gradient_valid};
pub use tolerances::TOLERANCE_ISOLINE_CROSSING;
pub use aircraft_state_filter::AircraftStateFilter;
