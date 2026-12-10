// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! `AATTaskFactory.cpp`.
use super::constraints::{TaskFactoryConstraints, c};
use super::legal_point_set::LegalPointSet;
use super::rt_task_factory::{RT_FINISH_TYPES, RT_START_TYPES};
use crate::ordered::task_point_factory_type::TaskPointFactoryType as T;

pub const AAT_CONSTRAINTS: TaskFactoryConstraints = c(true, false, false, false, true, 2, 13);
pub const AAT_START_TYPES: LegalPointSet = RT_START_TYPES;
pub const AAT_IM_TYPES: LegalPointSet = LegalPointSet::of(&[
    T::AAT_CYLINDER,
    T::AAT_SEGMENT,
    T::AAT_ANNULAR_SECTOR,
    T::AAT_KEYHOLE,
]);
pub const AAT_FINISH_TYPES: LegalPointSet = RT_FINISH_TYPES;

/// `AATTaskFactory::GetMutatedPointType`; `base` ist die Basisversion
/// (`AbstractTaskFactory::GetMutatedPointType`).
pub fn get_mutated_point_type(oldtype: T, base: impl FnOnce() -> T) -> T {
    match oldtype {
        T::CUSTOM_KEYHOLE
        | T::DAEC_KEYHOLE
        | T::BGAFIXEDCOURSE_SECTOR
        | T::BGAENHANCEDOPTION_SECTOR => base(),
        T::FAI_SECTOR | T::SYMMETRIC_QUADRANT | T::AST_CYLINDER | T::MAT_CYLINDER => {
            T::AAT_CYLINDER
        }
        _ => oldtype,
    }
}
