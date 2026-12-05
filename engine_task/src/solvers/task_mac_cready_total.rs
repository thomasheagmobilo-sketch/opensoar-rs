// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use std::rc::Rc;

use engine_glide::task_solution::glide_solution_planned;
use engine_glide::{AircraftState, FloatDuration, GlidePolar, GlideResult, GlideSettings};

use super::task_mac_cready::{TaskMacCready, TaskMacCreadyKind};
use crate::ordered::OrderedTaskPoint;

pub struct TaskMacCreadyTotal {
    pub base: TaskMacCready,
}

impl TaskMacCreadyTotal {
    pub fn new(
        points: &[Rc<OrderedTaskPoint>],
        active_task_point: usize,
        settings: &GlideSettings,
        gp: &GlidePolar,
    ) -> Self {
        Self {
            base: TaskMacCready::new(points, active_task_point, settings, gp),
        }
    }

    pub fn glide_solution(&mut self, aircraft: &AircraftState) -> GlideResult {
        self.base.glide_solution(&TotalKind, aircraft)
    }

    pub fn get_active_solution(&self) -> &GlideResult {
        self.base.get_active_solution()
    }

    #[allow(clippy::manual_range_contains)] // bitgleich zu C++: NaN-Verhalten von x<a||x>b
    pub fn effective_distance(&self, time_remaining: FloatDuration) -> f64 {
        let mut t_total: FloatDuration = 0.0;
        let mut d_total = 0.0;
        for i in (0..self.base.points.len()).rev() {
            let result = &self.base.leg_solutions[i];
            if result.is_ok() && result.time_elapsed > 0.0 {
                let p = (time_remaining - t_total) / result.time_elapsed;
                if p >= 0.0 && p <= 1.0 {
                    return d_total + p * result.vector.distance;
                }
                d_total += result.vector.distance;
                t_total += result.time_elapsed;
            }
        }
        d_total
    }

    pub fn effective_leg_distance(&self, time_remaining: FloatDuration) -> f64 {
        let result = self.base.get_active_solution();
        if result.time_elapsed <= 0.0 {
            return 0.0;
        }
        let p = time_remaining / result.time_elapsed;
        p * result.vector.distance
    }
}

struct TotalKind;

impl TaskMacCreadyKind for TotalKind {
    fn get_min_height(&self, _state: &AircraftState) -> f64 {
        0.0
    }

    fn solve_point(
        &self,
        base: &TaskMacCready,
        tp: &OrderedTaskPoint,
        aircraft: &AircraftState,
        min_h: f64,
    ) -> GlideResult {
        glide_solution_planned(tp, aircraft, &base.settings, &base.glide_polar, min_h)
    }

    fn get_aircraft_start(&self, base: &TaskMacCready, aircraft: &AircraftState) -> AircraftState {
        let tp = &base.points[0];
        if tp.has_entered() {
            tp.get_scored_state()
        } else if aircraft.location.is_valid() {
            *aircraft
        } else {
            let mut a2 = *aircraft;
            a2.location = tp.get_location();
            a2
        }
    }
}
