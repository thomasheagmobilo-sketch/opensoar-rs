// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use std::rc::Rc;

use engine_glide::{AircraftState, FloatDuration, GlidePolar, GlideResult, GlideSettings};
use math_core::ZeroFinder;

use super::task_mac_cready_remaining::TaskMacCreadyRemaining;
use crate::ordered::OrderedTaskPoint;

const TOLERANCE: f64 = 0.002;

pub struct TaskMinTarget {
    tm: TaskMacCreadyRemaining,
    res: GlideResult,
    aircraft: AircraftState,
    t_remaining: FloatDuration,
    tp_start: Rc<OrderedTaskPoint>,
    force_current: bool,
}

impl TaskMinTarget {
    pub fn new(
        tps: &[Rc<OrderedTaskPoint>],
        active_task_point: usize,
        aircraft: &AircraftState,
        settings: &GlideSettings,
        gp: &GlidePolar,
        t_remaining: FloatDuration,
        ts: &Rc<OrderedTaskPoint>,
    ) -> Self {
        Self {
            // Anreise zum Start ignorieren
            tm: TaskMacCreadyRemaining::new(tps, active_task_point, settings, gp, false),
            res: GlideResult::blank(),
            aircraft: *aircraft,
            t_remaining,
            tp_start: ts.clone(),
            force_current: false,
        }
    }

    /// Zugriff fuer Pruefungen: `tm.has_targets()`.
    pub fn has_targets(&self) -> bool {
        self.tm.has_targets()
    }

    /// Zugriff fuer Pruefungen: letztes `res`.
    pub fn result(&self) -> &GlideResult {
        &self.res
    }

    fn valid(&self, _tp: f64) -> bool {
        self.res.is_ok()
    }

    pub fn search(&mut self, tp: f64) -> f64 {
        if !self.tm.has_targets() {
            // nichts einzustellen
            return tp;
        }
        self.force_current = false;
        let p = self.find_zero(tp);
        if self.valid(p) {
            p
        } else {
            self.force_current = true;
            self.find_zero(tp)
        }
    }

    fn set_range(&mut self, p: f64) {
        self.tm.set_range(p, self.force_current);
        self.tp_start.scan_distance_remaining(&self.aircraft.location);
    }
}

impl ZeroFinder for TaskMinTarget {
    fn xmin(&self) -> f64 {
        0.0
    }
    fn xmax(&self) -> f64 {
        1.0
    }
    fn tolerance(&self) -> f64 {
        TOLERANCE
    }
    fn f(&mut self, p: f64) -> f64 {
        self.set_range(p);
        self.res = self.tm.glide_solution(&self.aircraft);
        self.res.time_elapsed - self.t_remaining
    }
}
