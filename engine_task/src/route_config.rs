// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum RouteMode {
    NONE = 0,
    TERRAIN = 1,
    AIRSPACE = 2,
    BOTH = 3,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum RoutePolar {
    TASK = 0,
    SAFETY = 1,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ReachMode {
    OFF = 0,
    STRAIGHT = 1,
    TURNING = 2,
}

#[derive(Clone, Debug)]
pub struct RoutePlannerConfig {
    pub mode: RouteMode,
    pub allow_climb: bool,
    pub use_ceiling: bool,
    pub safety_height_terrain: f64,
    pub reach_calc_mode: ReachMode,
    pub reach_polar_mode: RoutePolar,
}

impl RoutePlannerConfig {
    pub fn default_values() -> Self {
        Self {
            mode: RouteMode::NONE,
            allow_climb: true,
            use_ceiling: false,
            safety_height_terrain: 150.0,
            reach_calc_mode: ReachMode::STRAIGHT,
            reach_polar_mode: RoutePolar::SAFETY,
        }
    }

    pub fn set_defaults(&mut self) {
        *self = Self::default_values();
    }

    pub fn is_terrain_enabled(&self) -> bool {
        self.mode == RouteMode::TERRAIN || self.mode == RouteMode::BOTH
    }

    pub fn is_airspace_enabled(&self) -> bool {
        self.mode == RouteMode::AIRSPACE || self.mode == RouteMode::BOTH
    }

    pub fn is_reach_enabled(&self) -> bool {
        self.reach_calc_mode != ReachMode::OFF
    }

    pub fn is_turning_reach_enabled(&self) -> bool {
        self.reach_calc_mode == ReachMode::TURNING
    }
}

impl Default for RoutePlannerConfig {
    fn default() -> Self {
        Self::default_values()
    }
}
