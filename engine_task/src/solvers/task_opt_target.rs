// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use std::rc::Rc;

use engine_glide::{AircraftState, GlidePolar, GlideResult, GlideSettings};
use geo_core::flat::FlatProjection;
use math_core::ZeroFinder;

use super::task_mac_cready_remaining::TaskMacCreadyRemaining;
use crate::ordered::{AatIsolineSegment, OrderedTaskPoint};

const TOLERANCE: f64 = 0.01;
const XMIN: f64 = 0.02;
const XMAX: f64 = 0.98;

pub struct TaskOptTarget {
    tm: TaskMacCreadyRemaining,
    res: GlideResult,
    aircraft: AircraftState,
    tp_start: Rc<OrderedTaskPoint>,
    tp_current: Rc<OrderedTaskPoint>,
    iso: AatIsolineSegment,
}

impl TaskOptTarget {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        tps: &[Rc<OrderedTaskPoint>],
        active_task_point: usize,
        aircraft: &AircraftState,
        settings: &GlideSettings,
        gp: &GlidePolar,
        tp_current: &Rc<OrderedTaskPoint>,
        projection: &FlatProjection,
        ts: &Rc<OrderedTaskPoint>,
    ) -> Self {
        Self {
            // Anreise zum Start ignorieren
            tm: TaskMacCreadyRemaining::new(tps, active_task_point, settings, gp, false),
            res: GlideResult::blank(),
            aircraft: *aircraft,
            tp_start: ts.clone(),
            tp_current: tp_current.clone(),
            iso: AatIsolineSegment::new(tp_current, projection),
        }
    }

    /// Zugriff fuer Pruefungen: `iso.IsValid()`.
    pub fn iso_is_valid(&self) -> bool {
        self.iso.is_valid()
    }

    /// Zugriff fuer Pruefungen: letztes `res`.
    pub fn result(&self) -> &GlideResult {
        &self.res
    }

    pub fn valid(&mut self, tp: f64) -> bool {
        self.f(tp);
        self.res.is_ok()
    }

    pub fn search(&mut self, tp: f64) -> f64 {
        if self.tp_current.is_target_locked() {
            // kann sich nicht bewegen
            return -1.0;
        }
        if self.iso.is_valid() {
            self.tm.target_save();
            let t = self.find_min(tp);
            if !self.valid(t) {
                // ungültig: alten Wert wiederherstellen
                self.tm.target_restore();
                -1.0
            } else {
                t
            }
        } else {
            -1.0
        }
    }

    #[allow(clippy::manual_clamp)] // bitgleich zu C++: NaN/-0.0 wie std::min/max
    fn set_target(&mut self, p: f64) {
        // std::clamp(p, xmin, xmax)
        let c = if p < XMIN {
            XMIN
        } else if XMAX < p {
            XMAX
        } else {
            p
        };
        let loc = self.iso.parametric(c);
        self.tp_current.set_target(loc, false);
        self.tp_start.scan_distance_remaining(&self.aircraft.location);
    }
}

impl ZeroFinder for TaskOptTarget {
    fn xmin(&self) -> f64 {
        XMIN
    }
    fn xmax(&self) -> f64 {
        XMAX
    }
    fn tolerance(&self) -> f64 {
        TOLERANCE
    }
    fn f(&mut self, p: f64) -> f64 {
        self.set_target(p);
        self.res = self.tm.glide_solution(&self.aircraft);
        self.res.time_elapsed
    }
}
