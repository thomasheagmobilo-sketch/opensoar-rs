// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use super::fai_triangle_rules::{LARGE_THRESHOLD_500, LARGE_THRESHOLD_FAI};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Threshold {
    FAI,
    KM500,
    MAX,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FAITriangleSettings {
    pub threshold: Threshold,
}

impl FAITriangleSettings {
    pub const fn default_values() -> Self {
        Self {
            threshold: Threshold::FAI,
        }
    }

    pub fn set_defaults(&mut self) {
        self.threshold = Threshold::FAI;
    }

    pub fn get_threshold(&self) -> f64 {
        match self.threshold {
            Threshold::FAI => LARGE_THRESHOLD_FAI,
            Threshold::KM500 => LARGE_THRESHOLD_500,
            Threshold::MAX => 0.0,
        }
    }
}

impl Default for FAITriangleSettings {
    fn default() -> Self {
        Self::default_values()
    }
}
