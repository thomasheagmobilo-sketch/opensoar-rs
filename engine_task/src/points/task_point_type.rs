// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum TaskPointType {
    UNORDERED = 0,
    START = 1,
    AST = 2,
    AAT = 3,
    FINISH = 4,
}
