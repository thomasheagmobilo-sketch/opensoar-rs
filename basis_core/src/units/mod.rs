// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

pub mod unit;
pub mod group;
pub mod descriptor;
pub mod system;
pub mod settings;
#[allow(clippy::module_inception)] // Dateistruktur 1:1 zu C++
pub mod units;
pub mod units_store;
pub mod units_glue;

pub use unit::Unit;
pub use group::UnitGroup;
pub use descriptor::{UnitDescriptor, get_unit_name, UNIT_DESCRIPTORS};
pub use system::{to_sys_unit, to_user_unit};
pub use settings::UnitSetting;
pub use units_store::{UnitStoreItem, PRESETS};
pub use units_glue::{LanguageDetector, MetricDefaultDetector};
