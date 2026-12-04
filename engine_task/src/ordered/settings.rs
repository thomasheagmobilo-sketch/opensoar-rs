// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::ordered::finish_constraints::FinishConstraints;
use crate::ordered::start_constraints::StartConstraints;
use crate::shapes::FAITriangleSettings;

#[derive(Clone, Debug)]
pub struct OrderedTaskSettings {
    pub aat_min_time: f64,
    pub start_constraints: StartConstraints,
    pub finish_constraints: FinishConstraints,
    pub fai_triangle: FAITriangleSettings,
}

impl OrderedTaskSettings {
    pub fn default_values() -> Self {
        Self {
            aat_min_time: 10800.0,
            start_constraints: StartConstraints::default_values(),
            finish_constraints: FinishConstraints::default_values(),
            fai_triangle: FAITriangleSettings::default_values(),
        }
    }

    pub fn set_defaults(&mut self) {
        self.aat_min_time = 10800.0;
        self.start_constraints.set_defaults();
        self.finish_constraints.set_defaults();
        self.fai_triangle.set_defaults();
    }
}

impl Default for OrderedTaskSettings {
    fn default() -> Self {
        Self::default_values()
    }
}
