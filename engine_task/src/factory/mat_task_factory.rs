// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! `MatTaskFactory.cpp`.
use super::constraints::{TaskFactoryConstraints, c};
use super::legal_point_set::LegalPointSet;
use crate::ordered::task_point_factory_type::TaskPointFactoryType as T;

pub const MAT_CONSTRAINTS: TaskFactoryConstraints = c(true, false, false, false, false, 2, 30);
pub const MAT_START_TYPES: LegalPointSet = LegalPointSet::of(&[T::START_CYLINDER]);
pub const MAT_IM_TYPES: LegalPointSet = LegalPointSet::of(&[T::MAT_CYLINDER]);
pub const MAT_FINISH_TYPES: LegalPointSet =
    LegalPointSet::of(&[T::FINISH_LINE, T::FINISH_CYLINDER]);

/// `MatTaskFactory::GetMutatedPointType`.
pub fn get_mutated_point_type(oldtype: T) -> T {
    match oldtype {
        T::FINISH_SECTOR => T::FINISH_CYLINDER,
        T::START_LINE | T::START_BGA | T::START_SECTOR => T::START_CYLINDER,
        T::CUSTOM_KEYHOLE
        | T::DAEC_KEYHOLE
        | T::BGAFIXEDCOURSE_SECTOR
        | T::BGAENHANCEDOPTION_SECTOR
        | T::FAI_SECTOR
        | T::AST_CYLINDER
        | T::AAT_SEGMENT
        | T::AAT_CYLINDER
        | T::AAT_ANNULAR_SECTOR
        | T::AAT_KEYHOLE
        | T::SYMMETRIC_QUADRANT => T::MAT_CYLINDER,
        _ => oldtype,
    }
}
