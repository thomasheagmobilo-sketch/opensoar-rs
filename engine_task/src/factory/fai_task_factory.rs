// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! `FAITaskFactory.cpp`.
use super::constraints::{TaskFactoryConstraints, c};
use super::legal_point_set::LegalPointSet;
use crate::ordered::settings::OrderedTaskSettings;
use crate::ordered::task_point_factory_type::TaskPointFactoryType as T;
use geo_core::AltitudeReference;

pub const FAI_CONSTRAINTS: TaskFactoryConstraints = c(true, true, false, false, false, 2, 13);
pub const FAI_START_TYPES: LegalPointSet = LegalPointSet::of(&[T::START_SECTOR, T::START_LINE]);
pub const FAI_IM_TYPES: LegalPointSet = LegalPointSet::of(&[T::FAI_SECTOR, T::AST_CYLINDER]);
pub const FAI_FINISH_TYPES: LegalPointSet = LegalPointSet::of(&[T::FINISH_SECTOR, T::FINISH_LINE]);

/// `FAITaskFactory::UpdateOrderedTaskSettings` (nach der Basisversion).
pub fn update_ordered_task_settings(to: &mut OrderedTaskSettings) {
    to.start_constraints.max_speed = 0.0;
    to.start_constraints.max_height = 0;
    to.start_constraints.max_height_ref = AltitudeReference::AGL;
    to.finish_constraints.min_height = 0;
}

/// `FAITaskFactory::GetMutatedPointType`.
pub fn get_mutated_point_type(oldtype: T) -> T {
    match oldtype {
        T::START_CYLINDER | T::START_BGA => T::START_SECTOR,
        T::AAT_KEYHOLE
        | T::CUSTOM_KEYHOLE
        | T::DAEC_KEYHOLE
        | T::BGAFIXEDCOURSE_SECTOR
        | T::BGAENHANCEDOPTION_SECTOR
        | T::AAT_ANNULAR_SECTOR
        | T::AAT_SEGMENT
        | T::SYMMETRIC_QUADRANT => T::FAI_SECTOR,
        T::FINISH_CYLINDER => T::FINISH_SECTOR,
        T::AAT_CYLINDER | T::MAT_CYLINDER => T::AST_CYLINDER,
        _ => oldtype,
    }
}

/// `FAITaskFactory::GetPointDefaultSizes`: (start, turnpoint, finish).
pub fn get_point_default_sizes() -> (f64, f64, f64) {
    (1000.0, 500.0, 1000.0)
}
