// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use std::rc::Rc;

use engine_glide::task_solution::glide_solution_travelled;
use engine_glide::{AircraftState, GlidePolar, GlideResult, GlideSettings};

use super::task_mac_cready::{TaskMacCready, TaskMacCreadyKind};
use crate::ordered::OrderedTaskPoint;

pub struct TaskMacCreadyTravelled {
    pub base: TaskMacCready,
}

impl TaskMacCreadyTravelled {
    /// Punkte 0..=active_task_point wie in C++ (`next(begin, active + 1)`).
    pub fn new(
        points: &[Rc<OrderedTaskPoint>],
        active_task_point: usize,
        settings: &GlideSettings,
        gp: &GlidePolar,
    ) -> Self {
        let end = (active_task_point + 1).min(points.len());
        Self {
            base: TaskMacCready::new(&points[..end], active_task_point, settings, gp),
        }
    }

    pub fn glide_solution(&mut self, aircraft: &AircraftState) -> GlideResult {
        self.base.glide_solution(&TravelledKind, aircraft)
    }

    pub fn set_mc(&mut self, mc: f64) {
        self.base.set_mc(mc);
    }

    pub fn set_cruise_efficiency(&mut self, ce: f64) {
        self.base.set_cruise_efficiency(ce);
    }

    pub fn get_active_solution(&self) -> &GlideResult {
        self.base.get_active_solution()
    }
}

struct TravelledKind;

impl TaskMacCreadyKind for TravelledKind {
    fn get_min_height(&self, aircraft: &AircraftState) -> f64 {
        aircraft.altitude
    }

    fn solve_point(
        &self,
        base: &TaskMacCready,
        tp: &OrderedTaskPoint,
        aircraft: &AircraftState,
        min_h: f64,
    ) -> GlideResult {
        glide_solution_travelled(tp, aircraft, &base.settings, &base.glide_polar, min_h)
    }

    fn get_aircraft_start(&self, base: &TaskMacCready, aircraft: &AircraftState) -> AircraftState {
        let tp = &base.points[0];
        if tp.has_entered() {
            tp.get_exited_state()
        } else {
            *aircraft
        }
    }
}
