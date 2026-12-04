// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use std::rc::Rc;

use engine_glide::{AircraftState, FloatDuration, GlidePolar, GlideSettings};

use super::task_mac_cready_travelled::TaskMacCreadyTravelled;
use crate::ordered::OrderedTaskPoint;

pub const TOLERANCE_CRUISE_EFFICIENCY: f64 = 0.001;

/// Gemeinsamer Teil von `TaskSolveTravelled`. `SOLVE_ZERO` ist in C++ definiert,
/// daher ist `time_error` vorzeichenbehaftet und `search` ruft `find_zero`.
pub struct TaskSolveTravelled {
    pub xmin: f64,
    pub xmax: f64,
    pub tolerance: f64,
    aircraft: AircraftState,
    inv_dt: f64,
    dt: FloatDuration,
    pub tm: TaskMacCreadyTravelled,
}

impl TaskSolveTravelled {
    pub fn new(
        tps: &[Rc<OrderedTaskPoint>],
        active_task_point: usize,
        aircraft: &AircraftState,
        settings: &GlideSettings,
        gp: &GlidePolar,
        xmin: f64,
        xmax: f64,
    ) -> Self {
        let tm = TaskMacCreadyTravelled::new(tps, active_task_point, settings, gp);
        let dt = aircraft.time - tps[0].get_entered_state().time;
        let inv_dt = if dt > 0.0 { 1.0 / dt } else { 0.0 };
        Self {
            xmin,
            xmax,
            tolerance: TOLERANCE_CRUISE_EFFICIENCY,
            aircraft: *aircraft,
            inv_dt,
            dt,
            tm,
        }
    }

    pub fn time_error(&mut self) -> f64 {
        let res = self.tm.glide_solution(&self.aircraft);
        if !res.is_ok() {
            // Großer Wert, damit der ZeroFinder den Aufruf ignoriert.
            return 999999.0;
        }
        let mut d = res.time_elapsed - self.dt;
        d += res.time_virtual;
        d * self.inv_dt
    }
}
