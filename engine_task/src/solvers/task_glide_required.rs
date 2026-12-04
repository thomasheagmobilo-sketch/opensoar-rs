// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use std::rc::Rc;

use engine_glide::{AircraftState, GlidePolar, GlideResult, GlideSettings};
use math_core::ZeroFinder;

use super::task_mac_cready_remaining::TaskMacCreadyRemaining;
use crate::ordered::OrderedTaskPoint;

const TOLERANCE: f64 = 0.001;

pub struct TaskGlideRequired {
    tm: TaskMacCreadyRemaining,
    res: GlideResult,
    aircraft: AircraftState,
}

impl TaskGlideRequired {
    pub fn new(
        tps: &[Rc<OrderedTaskPoint>],
        active_task_point: usize,
        aircraft: &AircraftState,
        settings: &GlideSettings,
        gp: &GlidePolar,
    ) -> Self {
        let mut tm = TaskMacCreadyRemaining::new(tps, active_task_point, settings, gp, true);
        tm.set_mc(0.0);
        Self {
            tm,
            res: GlideResult::blank(),
            aircraft: *aircraft,
        }
    }

    pub fn new_single(
        tp: &Rc<OrderedTaskPoint>,
        aircraft: &AircraftState,
        settings: &GlideSettings,
        gp: &GlidePolar,
    ) -> Self {
        let mut tm = TaskMacCreadyRemaining::new_single(tp, settings, gp);
        tm.set_mc(0.0);
        Self {
            tm,
            res: GlideResult::blank(),
            aircraft: *aircraft,
        }
    }

    pub fn search(&mut self, s: f64) -> f64 {
        let a = self.find_zero(s);
        a / self.res.v_opt
    }
}

impl ZeroFinder for TaskGlideRequired {
    fn xmin(&self) -> f64 {
        -10.0
    }
    fn xmax(&self) -> f64 {
        10.0
    }
    fn tolerance(&self) -> f64 {
        TOLERANCE
    }
    fn f(&mut self, s: f64) -> f64 {
        self.res = self.tm.glide_sink(&self.aircraft, s);
        self.res.altitude_difference
    }
}
