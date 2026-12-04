// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Engine/Airspace/AirspaceWarningConfig.{hpp,cpp}

use crate::class::AirspaceClass;
use crate::warning::Duration;

pub const AIRSPACECLASSCOUNT: usize = AirspaceClass::AIRSPACECLASSCOUNT as usize;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AirspaceWarningConfig {
    pub warning_time: Duration,
    pub repetitive_sound: bool,
    pub acknowledgement_time: Duration,
    pub altitude_warning_margin: u32,
    pub class_warnings: [bool; AIRSPACECLASSCOUNT],
}

impl Default for AirspaceWarningConfig {
    /// Im Original uninitialisiert; hier mit 0/false belegt.
    fn default() -> Self {
        Self {
            warning_time: 0,
            repetitive_sound: false,
            acknowledgement_time: 0,
            altitude_warning_margin: 0,
            class_warnings: [false; AIRSPACECLASSCOUNT],
        }
    }
}

impl AirspaceWarningConfig {
    pub fn set_defaults(&mut self) {
        self.warning_time = 30;
        self.repetitive_sound = false;
        self.acknowledgement_time = 30;
        self.altitude_warning_margin = 100;
        for c in self.class_warnings.iter_mut() {
            *c = true;
        }
        self.class_warnings[AirspaceClass::CLASSE as usize] = false;
        self.class_warnings[AirspaceClass::CLASSF as usize] = false;
        self.class_warnings[AirspaceClass::CLASSG as usize] = false;
        self.class_warnings[AirspaceClass::AATASK as usize] = false;
        self.class_warnings[AirspaceClass::FIS_SECTOR as usize] = false;
    }

    pub fn is_class_enabled(&self, cls: AirspaceClass) -> bool {
        assert!((cls as usize) < AIRSPACECLASSCOUNT);
        self.class_warnings[cls as usize]
    }
}
