// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
/// VarioSettings.cpp
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VarioSoundSettings {
    pub enabled: bool,
    pub volume: u8,
    pub dead_band_enabled: bool,
    pub min_frequency: u32,
    pub zero_frequency: u32,
    pub max_frequency: u32,
    pub min_period_ms: u32,
    pub max_period_ms: u32,
    pub min_dead: f64,
    pub max_dead: f64,
}

impl VarioSoundSettings {
    pub fn set_defaults(&mut self) {
        self.enabled = false;
        self.volume = 80;
        self.dead_band_enabled = false;
        self.min_frequency = 200;
        self.zero_frequency = 500;
        self.max_frequency = 1500;
        self.min_period_ms = 150;
        self.max_period_ms = 600;
        self.min_dead = -0.3;
        self.max_dead = 0.1;
    }
}
