// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use basis_core::TimeStamp;
use engine_glide::FloatDuration;

use super::incremental_speed_computer::IncrementalSpeedComputer;
use crate::stats::DistanceStat;

pub struct DistanceStatComputer {
    incremental_speed: IncrementalSpeedComputer,
}

impl DistanceStatComputer {
    pub fn new(is_positive: bool) -> Self {
        Self {
            incremental_speed: IncrementalSpeedComputer::new(is_positive),
        }
    }

    pub fn calc_speed(&mut self, data: &mut DistanceStat, time: FloatDuration) {
        if time > 0.0 && data.is_defined() {
            data.speed = data.get_distance() / time;
        } else {
            data.speed = 0.0;
        }
    }

    pub fn calc_incremental_speed(&mut self, data: &mut DistanceStat, time: TimeStamp) {
        self.incremental_speed.compute(data, time);
    }

    pub fn reset_incremental_speed(&mut self, data: &mut DistanceStat) {
        self.incremental_speed.reset(data);
    }



}

