// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use basis_core::{DeltaTime, TimeStamp};
use math_core::DifferentialWindowFilter;

use crate::stats::{TaskStats, WindowStats};

pub struct WindowStatsComputer {
    travelled_distance: DifferentialWindowFilter<60>,
    minute_clock: DeltaTime,
}

struct WindowSnapshot {
    task_valid: bool,
    started: bool,
    travelled_defined: bool,
    travelled_distance: f64,
    task_finished: bool,
}

impl WindowStatsComputer {
    #[allow(clippy::new_without_default)] // API 1:1 zu C++-Konstruktor
    pub fn new() -> Self {
        Self {
            travelled_distance: DifferentialWindowFilter::new(),
            minute_clock: DeltaTime::new(),
        }
    }

    pub fn reset(&mut self) {
        self.travelled_distance.clear();
        self.minute_clock.reset();
    }

    pub fn compute(
        &mut self,
        time: TimeStamp,
        task_stats: &TaskStats,
        stats: &mut WindowStats,
    ) {
        let snapshot = WindowSnapshot {
            task_valid: task_stats.task_valid,
            started: task_stats.start.has_started(),
            travelled_defined: task_stats.total.travelled.is_defined(),
            travelled_distance: if task_stats.total.travelled.is_defined() {
                task_stats.total.travelled.get_distance()
            } else {
                0.0
            },
            task_finished: task_stats.task_finished,
        };
        self.compute_snapshot(time, &snapshot, stats);
    }

    fn compute_snapshot(
        &mut self,
        time: TimeStamp,
        task_stats: &WindowSnapshot,
        stats: &mut WindowStats,
    ) {
        if !time.is_defined() {
            return;
        }

        if !task_stats.task_valid
            || !task_stats.started
            || !task_stats.travelled_defined
        {
            self.reset();
            stats.reset();
            return;
        }

        if task_stats.task_finished {
            return;
        }

        let dt = self.minute_clock.update(time, 59.0, 180.0);
        if dt < 0.0 {
            self.reset();
            stats.reset();
            return;
        }

        if dt <= 0.0 {
            return;
        }

        self.travelled_distance
            .push(time.to_duration(), task_stats.travelled_distance);

        stats.duration = self.travelled_distance.get_delta_x_checked();
        if stats.duration > 0.0 {
            stats.distance = self.travelled_distance.get_delta_y();
            stats.speed = stats.distance / stats.duration;
        }
    }

    #[allow(clippy::too_many_arguments)] // API 1:1 zu C++-Signatur
    pub(crate) fn compute_parts(
        &mut self,
        time: TimeStamp,
        task_valid: bool,
        started: bool,
        travelled_defined: bool,
        travelled_distance: f64,
        task_finished: bool,
        stats: &mut WindowStats,
    ) {
        let snapshot = WindowSnapshot {
            task_valid,
            started,
            travelled_defined,
            travelled_distance,
            task_finished,
        };
        self.compute_snapshot(time, &snapshot, stats);
    }


}

