// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

#[derive(Clone, Copy, Debug)]
pub struct GlideSettings {
    pub predict_wind_drift: bool,
}

impl GlideSettings {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self {
            predict_wind_drift: true,
        }
    }

    pub fn set_defaults(&mut self) {
        self.predict_wind_drift = true;
    }
}

