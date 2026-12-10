// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! `Constraints.hpp`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TaskFactoryConstraints {
    pub start_requires_arm: bool,
    pub task_scored: bool,
    pub fai_finish: bool,
    pub homogeneous_tps: bool,
    pub is_closed: bool,
    pub min_points: u32,
    pub max_points: u32,
}

impl TaskFactoryConstraints {
    pub const fn is_fixed_size(&self) -> bool {
        self.min_points == self.max_points
    }
}

/// Argumentreihenfolge wie die Initialisierer in den C++-Fabriken.
pub const fn c(
    task_scored: bool,
    fai_finish: bool,
    homogeneous_tps: bool,
    is_closed: bool,
    start_requires_arm: bool,
    min_points: u32,
    max_points: u32,
) -> TaskFactoryConstraints {
    TaskFactoryConstraints {
        start_requires_arm,
        task_scored,
        fai_finish,
        homogeneous_tps,
        is_closed,
        min_points,
        max_points,
    }
}
