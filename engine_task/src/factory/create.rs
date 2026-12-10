// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! `Create.cpp`: `CreateTaskFactory(type, task, behaviour)`.
use super::aat_task_factory::*;
use super::constraints::TaskFactoryConstraints;
use super::fai_goal_task_factory::FAI_GOAL_CONSTRAINTS;
use super::fai_or_task_factory::FAI_OR_CONSTRAINTS;
use super::fai_task_factory::*;
use super::fai_triangle_task_factory::FAI_TRIANGLE_CONSTRAINTS;
use super::legal_point_set::LegalPointSet;
use super::mat_task_factory::*;
use super::mixed_task_factory::*;
use super::rt_task_factory::*;
use super::touring_task_factory::*;
use crate::ordered::abstract_task_factory::TaskFactory;
use crate::ordered::ordered_task::OrderedTask;
use crate::ordered::task_factory_type::TaskFactoryType;

/// `CreateTaskFactory(type, task, behaviour)`: Fabrik des Typs `t` fuer `task`.
/// (Unterklassen-Konstruktor je Typ; `COUNT` ist im Original unerreichbar.)
pub fn create_task_factory(t: TaskFactoryType, task: &mut OrderedTask) -> TaskFactory<'_> {
    TaskFactory::with_type(task, t)
}

/// Konstruktor-Argumente der Fabrik: Randbedingungen und die drei Typmengen.
pub fn factory_parts(
    t: TaskFactoryType,
) -> (
    TaskFactoryConstraints,
    LegalPointSet,
    LegalPointSet,
    LegalPointSet,
) {
    match t {
        TaskFactoryType::RACING => (RT_CONSTRAINTS, RT_START_TYPES, RT_IM_TYPES, RT_FINISH_TYPES),
        TaskFactoryType::FAI_GENERAL => (
            FAI_CONSTRAINTS,
            FAI_START_TYPES,
            FAI_IM_TYPES,
            FAI_FINISH_TYPES,
        ),
        TaskFactoryType::FAI_TRIANGLE => (
            FAI_TRIANGLE_CONSTRAINTS,
            FAI_START_TYPES,
            FAI_IM_TYPES,
            FAI_FINISH_TYPES,
        ),
        TaskFactoryType::FAI_OR => (
            FAI_OR_CONSTRAINTS,
            FAI_START_TYPES,
            FAI_IM_TYPES,
            FAI_FINISH_TYPES,
        ),
        TaskFactoryType::FAI_GOAL => (
            FAI_GOAL_CONSTRAINTS,
            FAI_START_TYPES,
            FAI_IM_TYPES,
            FAI_FINISH_TYPES,
        ),
        TaskFactoryType::AAT => (
            AAT_CONSTRAINTS,
            AAT_START_TYPES,
            AAT_IM_TYPES,
            AAT_FINISH_TYPES,
        ),
        TaskFactoryType::MAT => (
            MAT_CONSTRAINTS,
            MAT_START_TYPES,
            MAT_IM_TYPES,
            MAT_FINISH_TYPES,
        ),
        TaskFactoryType::MIXED => (
            MIXED_CONSTRAINTS,
            MIXED_START_TYPES,
            MIXED_IM_TYPES,
            MIXED_FINISH_TYPES,
        ),
        TaskFactoryType::TOURING | TaskFactoryType::COUNT => (
            TOURING_CONSTRAINTS,
            TOURING_START_TYPES,
            TOURING_IM_TYPES,
            TOURING_FINISH_TYPES,
        ),
    }
}
