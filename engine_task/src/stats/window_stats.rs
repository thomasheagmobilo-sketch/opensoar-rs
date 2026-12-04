// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use engine_glide::FloatDuration;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindowStats {
    pub duration: FloatDuration,
    pub distance: f64,
    pub speed: f64,
}

impl WindowStats {
    pub const fn is_defined(&self) -> bool {
        self.duration >= 0.0
    }

    pub const fn reset(&mut self) {
        self.duration = -1.0;
    }


}

impl Default for WindowStats {
    fn default() -> Self {
        Self {
            duration: -1.0,
            distance: 0.0,
            speed: 0.0,
        }
    }
}
