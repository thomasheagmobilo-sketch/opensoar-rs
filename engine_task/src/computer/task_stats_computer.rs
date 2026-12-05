// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use basis_core::TimeStamp;
use math_core::Filter;

use super::element_stat_computer::ElementStatComputer;
use super::window_stats_computer::WindowStatsComputer;
use crate::stats::TaskStats;

pub struct TaskStatsComputer {
    pub total: ElementStatComputer,
    pub current_leg: ElementStatComputer,
    pub window: WindowStatsComputer,
    pub inst_speed_slow: Filter,
    pub inst_speed_fast: Filter,
}

impl TaskStatsComputer {
    #[allow(clippy::new_without_default)] // API 1:1 zu C++-Konstruktor
    pub fn new() -> Self {
        Self {
            total: ElementStatComputer::new(),
            current_leg: ElementStatComputer::new(),
            window: WindowStatsComputer::new(),
            inst_speed_slow: Filter::new(),
            inst_speed_fast: Filter::new(),
        }
    }

    pub fn reset(&mut self, data: &mut TaskStats) {
        self.total.reset(&mut data.total);
        self.current_leg.reset(&mut data.current_leg);

        data.last_hour.reset();
        self.window.reset();

        self.inst_speed_slow.design(180.0, false);
        self.inst_speed_fast.design(15.0, false);
        self.inst_speed_slow.reset(0.0);
        self.inst_speed_fast.reset(0.0);
    }

    pub fn compute_window(&mut self, time: TimeStamp, data: &mut TaskStats) {
        let travelled_defined = data.total.travelled.is_defined();
        self.window.compute_parts(
            time,
            data.task_valid,
            data.start.has_started(),
            travelled_defined,
            if travelled_defined {
                data.total.travelled.get_distance()
            } else {
                0.0
            },
            data.task_finished,
            &mut data.last_hour,
        );
    }


}

