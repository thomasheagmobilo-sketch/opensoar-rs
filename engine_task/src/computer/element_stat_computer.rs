// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use basis_core::TimeStamp;

use super::distance_stat_computer::DistanceStatComputer;
use super::task_vario_computer::TaskVarioComputer;
use crate::stats::ElementStat;

pub struct ElementStatComputer {
    pub remaining_effective: DistanceStatComputer,
    pub remaining: DistanceStatComputer,
    pub planned: DistanceStatComputer,
    pub travelled: DistanceStatComputer,
    pub vario: TaskVarioComputer,
    initialised: bool,
}

impl ElementStatComputer {
    #[allow(clippy::new_without_default)] // API 1:1 zu C++-Konstruktor
    pub fn new() -> Self {
        Self {
            remaining_effective: DistanceStatComputer::new(true),
            remaining: DistanceStatComputer::new(true),
            planned: DistanceStatComputer::new(true),
            travelled: DistanceStatComputer::new(false),
            vario: TaskVarioComputer::new(),
            initialised: false,
        }
    }

    pub fn reset(&mut self, data: &mut ElementStat) {
        self.initialised = false;
        self.calc_speeds(data, TimeStamp::undefined());
    }

    pub fn calc_speeds(&mut self, data: &mut ElementStat, time: TimeStamp) {
        self.remaining_effective
            .calc_speed(&mut data.remaining_effective, data.time_remaining_start);
        self.remaining
            .calc_speed(&mut data.remaining, data.time_remaining_now);
        self.planned
            .calc_speed(&mut data.planned, data.time_planned);
        self.travelled
            .calc_speed(&mut data.travelled, data.time_elapsed);

        if !self.initialised {
            if data.time_elapsed > 15.0 {
                self.initialised = true;
            }

            self.vario.reset(&mut data.vario, &data.solution_remaining);
            self.remaining_effective
                .reset_incremental_speed(&mut data.remaining_effective);
            self.remaining
                .reset_incremental_speed(&mut data.remaining);
            self.planned.reset_incremental_speed(&mut data.planned);
            self.travelled
                .reset_incremental_speed(&mut data.travelled);
            return;
        }

        self.remaining
            .calc_incremental_speed(&mut data.remaining, time);
        self.planned.calc_incremental_speed(&mut data.planned, time);
        self.travelled
            .calc_incremental_speed(&mut data.travelled, time);

        if data.solution_remaining.is_ok() {
            self.remaining_effective
                .calc_incremental_speed(&mut data.remaining_effective, time);
            self.vario.update(&mut data.vario, &data.solution_remaining);
        } else {
            self.remaining_effective
                .reset_incremental_speed(&mut data.remaining_effective);
            self.vario.reset(&mut data.vario, &data.solution_remaining);
        }
    }


}

