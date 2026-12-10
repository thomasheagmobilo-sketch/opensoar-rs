// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! InterfaceBlackboard.hpp/.cpp
use crate::live_blackboard::LiveBlackboard;
use computer::settings::ComputerSettings;
use computer::state::{DerivedInfo, MoreData};
use engine_task::stats::common_stats::CommonStats;
use std::ops::{Deref, DerefMut};

pub struct InterfaceBlackboard {
    pub live: LiveBlackboard,
}

impl Default for InterfaceBlackboard {
    fn default() -> Self {
        Self::new()
    }
}

impl Deref for InterfaceBlackboard {
    type Target = LiveBlackboard;
    fn deref(&self) -> &LiveBlackboard {
        &self.live
    }
}
impl DerefMut for InterfaceBlackboard {
    fn deref_mut(&mut self) -> &mut LiveBlackboard {
        &mut self.live
    }
}

impl InterfaceBlackboard {
    pub fn new() -> Self {
        Self { live: LiveBlackboard::new() }
    }

    pub fn read_blackboard_calculated(&mut self, derived_info: &DerivedInfo) {
        self.live.calculated_info = derived_info.clone();
    }

    pub fn read_blackboard_basic(&mut self, nmea_info: &MoreData) {
        self.live.gps_info = nmea_info.clone();
    }

    pub fn read_computer_settings(&mut self, settings: &ComputerSettings) {
        self.live.computer_settings = settings.clone();
    }

    pub fn read_common_stats(&mut self, common_stats: &CommonStats) {
        self.live.calculated_info.common_stats = common_stats.clone();
    }
}
