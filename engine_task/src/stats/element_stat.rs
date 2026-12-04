// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use basis_core::time::fdim;
use basis_core::TimeStamp;
use engine_glide::{FloatDuration, GlideResult};
use geo_core::{GeoPoint, GeoVector};

use super::distance_stat::DistanceStat;
use super::task_vario::TaskVario;

#[derive(Clone, Debug)]
pub struct ElementStat {
    pub location_remaining: GeoPoint,
    pub vector_remaining: GeoVector,
    pub next_leg_vector: GeoVector,
    pub time_started: TimeStamp,
    pub time_elapsed: FloatDuration,
    pub time_remaining_now: FloatDuration,
    pub time_remaining_start: FloatDuration,
    pub time_planned: FloatDuration,
    pub gradient: f64,
    pub remaining_effective: DistanceStat,
    pub remaining: DistanceStat,
    pub planned: DistanceStat,
    pub travelled: DistanceStat,
    pub pirker: DistanceStat,
    pub solution_planned: GlideResult,
    pub solution_travelled: GlideResult,
    pub solution_remaining: GlideResult,
    pub solution_mc0: GlideResult,
    pub vario: TaskVario,
}

impl ElementStat {
    pub fn reset(&mut self) {
        self.location_remaining = GeoPoint::invalid();
        self.vector_remaining = GeoVector::invalid();
        self.next_leg_vector = GeoVector::invalid();

        self.time_started = TimeStamp::undefined();
        self.time_elapsed = 0.0;
        self.time_remaining_now = 0.0;
        self.time_remaining_start = 0.0;
        self.time_planned = 0.0;
        self.gradient = 0.0;

        self.remaining_effective.reset();
        self.remaining.reset();
        self.planned.reset();
        self.travelled.reset();
        self.pirker.reset();

        self.solution_planned.reset();
        self.solution_travelled.reset();
        self.solution_remaining.reset();
        self.solution_mc0.reset();

        self.vario.reset();
    }

    pub fn set_times(
        &mut self,
        until_start_s: FloatDuration,
        ts: TimeStamp,
        time: TimeStamp,
    ) {
        self.time_started = ts;

        if !self.time_started.is_defined() || !time.is_defined() {
            self.time_elapsed = 0.0;
        } else {
            self.time_elapsed = fdim(time, ts);
        }

        if self.solution_remaining.is_ok() {
            self.time_remaining_now = self.solution_remaining.time_elapsed;
            self.time_remaining_start = fdim(
                TimeStamp::new(self.time_remaining_now),
                TimeStamp::new(until_start_s),
            );
            self.time_planned = self.time_elapsed + self.time_remaining_start;
        } else {
            self.time_remaining_now = 0.0;
            self.time_remaining_start = 0.0;
            self.time_planned = 0.0;
        }
    }

    pub fn is_achievable(&self) -> bool {
        self.solution_remaining.is_ok()
    }



}

impl Default for ElementStat {
    fn default() -> Self {
        let mut result = Self {
            location_remaining: GeoPoint::invalid(),
            vector_remaining: GeoVector::invalid(),
            next_leg_vector: GeoVector::invalid(),
            time_started: TimeStamp::undefined(),
            time_elapsed: 0.0,
            time_remaining_now: 0.0,
            time_remaining_start: 0.0,
            time_planned: 0.0,
            gradient: 0.0,
            remaining_effective: DistanceStat::default(),
            remaining: DistanceStat::default(),
            planned: DistanceStat::default(),
            travelled: DistanceStat::default(),
            pirker: DistanceStat::default(),
            solution_planned: GlideResult::blank(),
            solution_travelled: GlideResult::blank(),
            solution_remaining: GlideResult::blank(),
            solution_mc0: GlideResult::blank(),
            vario: TaskVario::default(),
        };
        result.reset();
        result
    }
}
