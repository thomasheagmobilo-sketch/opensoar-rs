// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! `RTTaskFactory.cpp`.
use super::constraints::{TaskFactoryConstraints, c};
use super::legal_point_set::LegalPointSet;
use crate::ordered::task_point_factory_type::TaskPointFactoryType as T;

pub const RT_CONSTRAINTS: TaskFactoryConstraints = c(true, false, false, false, false, 2, 30);

pub const RT_START_TYPES: LegalPointSet = LegalPointSet::of(&[
    T::START_LINE,
    T::START_CYLINDER,
    T::START_SECTOR,
    T::START_BGA,
]);

pub const RT_IM_TYPES: LegalPointSet = LegalPointSet::of(&[
    T::AST_CYLINDER,
    T::CUSTOM_KEYHOLE,
    T::DAEC_KEYHOLE,
    T::BGAFIXEDCOURSE_SECTOR,
    T::BGAENHANCEDOPTION_SECTOR,
    T::FAI_SECTOR,
    T::SYMMETRIC_QUADRANT,
]);

pub const RT_FINISH_TYPES: LegalPointSet =
    LegalPointSet::of(&[T::FINISH_LINE, T::FINISH_CYLINDER, T::FINISH_SECTOR]);

/// `RTTaskFactory::GetMutatedPointType`.
pub fn get_mutated_point_type(oldtype: T) -> T {
    match oldtype {
        T::AAT_KEYHOLE => T::CUSTOM_KEYHOLE,
        T::AAT_SEGMENT | T::AAT_ANNULAR_SECTOR | T::MAT_CYLINDER | T::AAT_CYLINDER => {
            T::AST_CYLINDER
        }
        _ => oldtype,
    }
}
