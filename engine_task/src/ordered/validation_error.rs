// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

/// `TaskValidationErrorType` (Factory/ValidationError.hpp).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
#[allow(non_camel_case_types)] // Namen 1:1 zu C++-Enum
pub enum TaskValidationErrorType {
    NO_VALID_START = 0,
    NO_VALID_FINISH = 1,
    TASK_NOT_CLOSED = 2,
    TASK_NOT_HOMOGENEOUS = 3,
    INCORRECT_NUMBER_TURNPOINTS = 4,
    EXCEEDS_MAX_TURNPOINTS = 5,
    UNDER_MIN_TURNPOINTS = 6,
    TURNPOINTS_NOT_UNIQUE = 7,
    EMPTY_TASK = 8,
    NON_FAI_OZS = 9,
    NON_MAT_OZS = 10,
    WRONG_SHAPE = 11,
    COUNT = 12,
}

/// `TaskValidationErrorSet` (EnumBitSet): Bit i entspricht dem Enum-Wert i.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct TaskValidationErrorSet(pub u32);

impl TaskValidationErrorSet {
    pub const fn new() -> Self {
        Self(0)
    }

    pub fn set(&mut self, t: TaskValidationErrorType) {
        self.0 |= 1u32 << (t as u32);
    }

    pub const fn bits(&self) -> u32 {
        self.0
    }
}

/// `IsError(TaskValidationErrorSet)`: alles ausser TURNPOINTS_NOT_UNIQUE ist ein Fehler.
pub fn is_error(set: TaskValidationErrorSet) -> bool {
    let warnings = 1u32 << (TaskValidationErrorType::TURNPOINTS_NOT_UNIQUE as u32);
    let all = (1u32 << (TaskValidationErrorType::COUNT as u32)) - 1;
    let errors = all & !warnings;
    (set.0 & errors) != 0
}
