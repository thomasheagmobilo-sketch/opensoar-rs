// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use std::rc::Rc;

use engine_glide::{AircraftState, GlidePolar, GlideResult, GlideSettings};
use math_core::ZeroFinder;

use super::task_mac_cready_remaining::TaskMacCreadyRemaining;
use crate::ordered::OrderedTaskPoint;

const TOLERANCE: f64 = 0.0001;
const TINY: f64 = 0.001;

pub struct TaskBestMc {
    xmin: f64,
    xmax: f64,
    tolerance: f64,
    tm: TaskMacCreadyRemaining,
    res: GlideResult,
    aircraft: AircraftState,
}

impl TaskBestMc {
    pub fn new(
        tps: &[Rc<OrderedTaskPoint>],
        active_task_point: usize,
        aircraft: &AircraftState,
        settings: &GlideSettings,
        gp: &GlidePolar,
        mc_min: f64,
    ) -> Self {
        Self {
            xmin: mc_min,
            xmax: 10.0,
            tolerance: TOLERANCE,
            tm: TaskMacCreadyRemaining::new(tps, active_task_point, settings, gp, true),
            res: GlideResult::blank(),
            aircraft: *aircraft,
        }
    }

    /// Einzelpunkt-Fassung (ZeroFinder-Bereich 0,1 bis 10).
    pub fn new_single(
        tp: &Rc<OrderedTaskPoint>,
        aircraft: &AircraftState,
        settings: &GlideSettings,
        gp: &GlidePolar,
    ) -> Self {
        Self {
            xmin: 0.1,
            xmax: 10.0,
            tolerance: TOLERANCE,
            tm: TaskMacCreadyRemaining::new_single(tp, settings, gp),
            res: GlideResult::blank(),
            aircraft: *aircraft,
        }
    }

    fn valid(&self, _mc: f64) -> bool {
        self.res.is_ok()
            && self.res.altitude_difference >= -2.0 * self.tolerance * self.res.vector.distance
    }

    pub fn search(&mut self, mc: f64) -> f64 {
        self.f(0.0);
        if self.valid(0.0) {
            // Echtes App-Verhalten (Android NDK -O2, ebenso Apple clang -O2):
            // ZeroFinder::find_zero ist [[gnu::pure]], daher nimmt der Compiler
            // an, dass `res` unverändert bleibt, und wertet valid(a) wie das
            // bereits wahre valid(0) aus (im Maschinencode belegt, 30.11.2026).
            // Die zweite Prüfung entfällt somit.
            return self.find_zero(mc);
        }
        mc
    }

    pub fn search_result(&mut self, mc: f64, result: &mut f64) -> bool {
        self.f(0.0);
        if self.valid(0.0) {
            // siehe search(): valid(a) wird bei -O2 als wahr übernommen
            *result = self.find_zero(mc);
            return true;
        }
        *result = mc;
        false
    }
}

impl ZeroFinder for TaskBestMc {
    fn xmin(&self) -> f64 {
        self.xmin
    }
    fn xmax(&self) -> f64 {
        self.xmax
    }
    fn tolerance(&self) -> f64 {
        self.tolerance
    }
    fn f(&mut self, mc: f64) -> f64 {
        // std::max(TINY, mc) == (TINY < mc) ? mc : TINY
        self.tm.set_mc(if TINY < mc { mc } else { TINY });
        self.res = self.tm.glide_solution(&self.aircraft);
        self.res.altitude_difference
    }
}
