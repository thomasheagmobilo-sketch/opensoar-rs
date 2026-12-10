// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
use crate::vario_settings::VarioSoundSettings;

/// Settings.cpp
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SoundSettings {
    pub sound_task_enabled: bool,
    pub sound_modes_enabled: bool,
    pub sound_deadband: u8,
    pub master_volume: u8,
    pub vario: VarioSoundSettings,
}

impl SoundSettings {
    pub fn set_defaults(&mut self) {
        self.sound_task_enabled = true;
        self.sound_modes_enabled = true;
        self.sound_deadband = 5;
        self.master_volume = 50;
        self.vario.set_defaults();
    }
}
