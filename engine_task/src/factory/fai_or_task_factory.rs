// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! `FAIORTaskFactory.cpp`: nur Randbedingungen, Rest wie die FAI-Fabrik.
use super::constraints::{TaskFactoryConstraints, c};

pub const FAI_OR_CONSTRAINTS: TaskFactoryConstraints = c(true, true, false, true, false, 3, 3);
