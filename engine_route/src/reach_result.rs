// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Engine/Route/ReachResult.hpp
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Validity {
    INVALID = 0,
    VALID = 1,
    UNREACHABLE = 2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReachResult {
    /// Reach with straight glide (terrain independent)
    pub direct: i32,
    /// Reach with terrain avoidance
    pub terrain: i32,
    pub terrain_valid: Validity,
}

impl ReachResult {
    /// C++: Felder unbelegt; hier Nullen (nur terrain_valid wird durch clear() gesetzt).
    pub fn new() -> Self {
        Self { direct: 0, terrain: 0, terrain_valid: Validity::INVALID }
    }

    pub fn clear(&mut self) {
        self.terrain_valid = Validity::INVALID;
    }

    pub fn is_reachable_direct(&self) -> bool {
        self.direct >= 0
    }

    pub fn is_reachable_terrain(&self) -> bool {
        self.terrain_valid == Validity::VALID && self.terrain >= 0
    }

    pub fn is_delta_considerable(&self) -> bool {
        if self.terrain_valid != Validity::VALID {
            return false;
        }
        let delta = self.direct.wrapping_sub(self.terrain).wrapping_abs();
        delta >= 10 && delta.wrapping_mul(100) / self.direct > 5
    }

    pub fn is_reach_relevant(&self) -> bool {
        self.terrain_valid == Validity::VALID && self.terrain != self.direct
    }

    pub fn add(&mut self, delta: i32) {
        self.direct = self.direct.wrapping_add(delta);
        self.terrain = self.terrain.wrapping_add(delta);
    }

    pub fn subtract(&mut self, delta: i32) {
        self.direct = self.direct.wrapping_sub(delta);
        self.terrain = self.terrain.wrapping_sub(delta);
    }
}

impl Default for ReachResult {
    fn default() -> Self {
        Self::new()
    }
}
