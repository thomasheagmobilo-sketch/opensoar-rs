// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! `TouringTaskFactory.cpp`.
use super::constraints::{TaskFactoryConstraints, c};
use super::legal_point_set::LegalPointSet;
use crate::ordered::settings::OrderedTaskSettings;
use crate::ordered::task_point_factory_type::TaskPointFactoryType as T;
use geo_core::AltitudeReference;

pub const TOURING_CONSTRAINTS: TaskFactoryConstraints = c(false, false, true, false, false, 2, 10);
pub const TOURING_START_TYPES: LegalPointSet = LegalPointSet::of(&[T::START_CYLINDER]);
pub const TOURING_IM_TYPES: LegalPointSet = LegalPointSet::of(&[T::FAI_SECTOR]);
pub const TOURING_FINISH_TYPES: LegalPointSet = LegalPointSet::of(&[T::FINISH_CYLINDER]);

/// `TouringTaskFactory::UpdateOrderedTaskSettings` (nach der Basisversion).
pub fn update_ordered_task_settings(to: &mut OrderedTaskSettings) {
    to.aat_min_time = 0.0;
    to.start_constraints.max_speed = 0.0;
    to.start_constraints.max_height = 0;
    to.start_constraints.max_height_ref = AltitudeReference::AGL;
    to.finish_constraints.min_height = 0;
}
