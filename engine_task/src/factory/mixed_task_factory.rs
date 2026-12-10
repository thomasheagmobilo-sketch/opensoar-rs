// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! `MixedTaskFactory.cpp`.
use super::constraints::{TaskFactoryConstraints, c};
use super::legal_point_set::LegalPointSet;
use crate::ordered::task_point_factory_type::TaskPointFactoryType as T;

pub const MIXED_CONSTRAINTS: TaskFactoryConstraints = c(true, false, false, false, true, 2, 10);
pub const MIXED_START_TYPES: LegalPointSet = LegalPointSet::of(&[
    T::START_LINE,
    T::START_CYLINDER,
    T::START_BGA,
    T::START_SECTOR,
]);
pub const MIXED_IM_TYPES: LegalPointSet = LegalPointSet::of(&[
    T::FAI_SECTOR,
    T::AST_CYLINDER,
    T::AAT_CYLINDER,
    T::AAT_SEGMENT,
    T::AAT_ANNULAR_SECTOR,
    T::CUSTOM_KEYHOLE,
    T::DAEC_KEYHOLE,
    T::BGAFIXEDCOURSE_SECTOR,
    T::BGAENHANCEDOPTION_SECTOR,
]);
pub const MIXED_FINISH_TYPES: LegalPointSet =
    LegalPointSet::of(&[T::FINISH_SECTOR, T::FINISH_LINE, T::FINISH_CYLINDER]);
