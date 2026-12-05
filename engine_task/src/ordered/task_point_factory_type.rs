// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
#[allow(non_camel_case_types)] // Namen 1:1 zu C++-Enum
pub enum TaskPointFactoryType {
    START_SECTOR = 0,
    START_LINE = 1,
    START_CYLINDER = 2,
    FAI_SECTOR = 3,
    CUSTOM_KEYHOLE = 4,
    DAEC_KEYHOLE = 5,
    BGAFIXEDCOURSE_SECTOR = 6,
    BGAENHANCEDOPTION_SECTOR = 7,
    AST_CYLINDER = 8,
    MAT_CYLINDER = 9,
    AAT_CYLINDER = 10,
    AAT_SEGMENT = 11,
    FINISH_SECTOR = 12,
    FINISH_LINE = 13,
    FINISH_CYLINDER = 14,
    START_BGA = 15,
    AAT_ANNULAR_SECTOR = 16,
    SYMMETRIC_QUADRANT = 17,
    AAT_KEYHOLE = 18,
    COUNT = 19,
}
