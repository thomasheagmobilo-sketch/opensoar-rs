// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! `FAIGoalTaskFactory.cpp`: nur Randbedingungen, Rest wie die FAI-Fabrik.
use super::constraints::{TaskFactoryConstraints, c};

pub const FAI_GOAL_CONSTRAINTS: TaskFactoryConstraints = c(true, true, false, false, false, 2, 2);
