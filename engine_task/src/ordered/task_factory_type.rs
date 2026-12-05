// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
#[allow(non_camel_case_types)] // Namen 1:1 zu C++-Enum
pub enum TaskFactoryType {
    FAI_GENERAL = 0,
    FAI_TRIANGLE = 1,
    FAI_OR = 2,
    FAI_GOAL = 3,
    RACING = 4,
    AAT = 5,
    MAT = 6,
    MIXED = 7,
    TOURING = 8,
    COUNT = 9,
}

pub const fn is_fai(f: TaskFactoryType) -> bool {
    matches!(
        f,
        TaskFactoryType::FAI_GENERAL
            | TaskFactoryType::FAI_GOAL
            | TaskFactoryType::FAI_OR
            | TaskFactoryType::FAI_TRIANGLE
    )
}
