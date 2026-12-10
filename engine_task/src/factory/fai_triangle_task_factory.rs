// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! `FAITriangleTaskFactory.cpp`: Basis ist die FAI-Fabrik, nur die Randbedingungen
//! und `Validate` (zusaetzlich `WRONG_SHAPE`, siehe `ordered::task_factory::validate`).
use super::constraints::{TaskFactoryConstraints, c};

pub const FAI_TRIANGLE_CONSTRAINTS: TaskFactoryConstraints =
    c(true, true, false, false, false, 4, 4);
