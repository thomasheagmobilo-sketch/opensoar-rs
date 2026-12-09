// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! `AbstractTaskFactory`: Implementierung in `ordered/abstract_task_factory.rs`.
pub use crate::ordered::abstract_task_factory::{
    LegalAbstractPointType, LegalPointSet, TaskFactory, finish_types, get_oz_size,
    intermediate_types, start_types,
};
pub use crate::ordered::task_factory::{get_type, is_closed, is_homogeneous, is_unique};
