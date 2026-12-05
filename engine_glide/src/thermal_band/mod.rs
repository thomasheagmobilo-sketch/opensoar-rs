// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

#[allow(clippy::module_inception)] // Dateistruktur 1:1 zu C++
pub mod thermal_band;
pub mod thermal_encounter_band;
pub mod thermal_encounter_collection;
pub mod thermal_slice;

pub use thermal_band::ThermalBand;
pub use thermal_encounter_band::ThermalEncounterBand;
pub use thermal_encounter_collection::ThermalEncounterCollection;
pub use thermal_slice::ThermalSlice;
