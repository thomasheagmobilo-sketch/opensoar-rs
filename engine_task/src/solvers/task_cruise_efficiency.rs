// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use std::rc::Rc;

use engine_glide::{AircraftState, GlidePolar, GlideSettings};
use math_core::ZeroFinder;

use super::task_solve_travelled::TaskSolveTravelled;
use crate::ordered::OrderedTaskPoint;

pub struct TaskCruiseEfficiency {
    pub base: TaskSolveTravelled,
}

impl TaskCruiseEfficiency {
    pub fn new(
        tps: &[Rc<OrderedTaskPoint>],
        active_task_point: usize,
        aircraft: &AircraftState,
        settings: &GlideSettings,
        gp: &GlidePolar,
    ) -> Self {
        Self {
            base: TaskSolveTravelled::new(
                tps,
                active_task_point,
                aircraft,
                settings,
                gp,
                0.1,
                2.0,
            ),
        }
    }

    pub fn search(&mut self, ce: f64) -> f64 {
        self.find_zero(ce)
    }
}

impl ZeroFinder for TaskCruiseEfficiency {
    fn xmin(&self) -> f64 {
        self.base.xmin
    }
    fn xmax(&self) -> f64 {
        self.base.xmax
    }
    fn tolerance(&self) -> f64 {
        self.base.tolerance
    }
    fn f(&mut self, ce: f64) -> f64 {
        self.base.tm.set_cruise_efficiency(ce);
        self.base.time_error()
    }
}
