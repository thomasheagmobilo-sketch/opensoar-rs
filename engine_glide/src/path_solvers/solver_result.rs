// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SolverResult {
    INCOMPLETE = 0,
    VALID = 1,
    FAILED = 2,
}
