// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TaskVario {
    pub(crate) value: f64,
}

impl TaskVario {
    pub const fn reset(&mut self) {
        self.value = 0.0;
    }

    pub const fn get_value(&self) -> f64 {
        self.value
    }

}

impl Default for TaskVario {
    fn default() -> Self {
        Self { value: 0.0 }
    }
}
