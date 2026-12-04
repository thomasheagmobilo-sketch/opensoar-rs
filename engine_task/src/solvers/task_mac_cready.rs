// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use std::rc::Rc;

use engine_glide::task_solution::glide_solution_sink;
use engine_glide::{AircraftState, GlidePolar, GlideResult, GlideSettings};

use crate::ordered::OrderedTaskPoint;

/// Entspricht `TaskMacCready::MAX_SIZE`; weitere Punkte werden wie in C++ ignoriert.
pub const MAX_SIZE: usize = 32;

/// Die drei rein virtuellen Methoden der C++-Basisklasse.
pub trait TaskMacCreadyKind {
    fn get_min_height(&self, state: &AircraftState) -> f64;
    fn solve_point(
        &self,
        base: &TaskMacCready,
        tp: &OrderedTaskPoint,
        state: &AircraftState,
        min_h: f64,
    ) -> GlideResult;
    fn get_aircraft_start(&self, base: &TaskMacCready, state: &AircraftState) -> AircraftState;
}

/// Gemeinsamer Zustand von `TaskMacCready` (ohne die virtuellen Methoden).
pub struct TaskMacCready {
    pub(crate) points: Vec<Rc<OrderedTaskPoint>>,
    pub(crate) leg_solutions: Vec<GlideResult>,
    pub(crate) active_index: usize,
    pub(crate) settings: GlideSettings,
    pub(crate) glide_polar: GlidePolar,
}

impl TaskMacCready {
    pub fn new(
        points: &[Rc<OrderedTaskPoint>],
        active_index: usize,
        settings: &GlideSettings,
        glide_polar: &GlidePolar,
    ) -> Self {
        let pts: Vec<Rc<OrderedTaskPoint>> = points.iter().take(MAX_SIZE).cloned().collect();
        Self {
            points: pts,
            leg_solutions: (0..MAX_SIZE).map(|_| GlideResult::blank()).collect(),
            active_index,
            settings: *settings,
            glide_polar: glide_polar.clone(),
        }
    }

    pub fn glide_solution<K: TaskMacCreadyKind + ?Sized>(
        &mut self,
        kind: &K,
        aircraft: &AircraftState,
    ) -> GlideResult {
        let aircraft_min_height = kind.get_min_height(aircraft);
        let mut acc_gr = GlideResult::blank();
        let mut aircraft_predict = kind.get_aircraft_start(self, aircraft);

        for i in 0..self.points.len() {
            let elevation = self.points[i].elevation();
            // std::max(a, b) == (a < b) ? b : a
            let tp_min_height = if aircraft_min_height < elevation {
                elevation
            } else {
                aircraft_min_height
            };
            let tp = self.points[i].clone();
            let gr = kind.solve_point(self, &tp, &aircraft_predict, tp_min_height);
            self.leg_solutions[i] = gr.clone();
            if i == 0 {
                acc_gr = gr.clone();
            } else {
                acc_gr.add(&gr);
            }

            // Der Pilot geht nicht auf den nächsten Schenkel, wenn er zu tief ist.
            aircraft_predict.altitude = tp_min_height;
            if gr.altitude_difference > 0.0 {
                aircraft_predict.altitude += gr.altitude_difference;
            }
        }

        self.leg_solutions[self.active_index].calc_deferred();
        acc_gr.calc_deferred();
        acc_gr
    }

    pub fn glide_sink(&self, aircraft: &AircraftState, s: f64) -> GlideResult {
        let mut aircraft_predict = *aircraft;
        let mut acc_gr = GlideResult::blank();
        for i in 0..self.points.len() {
            let gr = glide_solution_sink(
                &*self.points[i],
                &aircraft_predict,
                &self.settings,
                &self.glide_polar,
                s,
            );
            aircraft_predict.altitude -= gr.height_glide;
            if i == 0 {
                acc_gr = gr;
            } else {
                acc_gr.altitude_difference = if gr.altitude_difference < acc_gr.altitude_difference
                {
                    gr.altitude_difference
                } else {
                    acc_gr.altitude_difference
                };
            }
        }
        acc_gr
    }

    pub fn set_mc(&mut self, mc: f64) {
        self.glide_polar.set_mc(mc);
    }

    pub fn set_cruise_efficiency(&mut self, ce: f64) {
        self.glide_polar.set_cruise_efficiency(ce);
    }

    pub fn get_active_solution(&self) -> &GlideResult {
        &self.leg_solutions[self.active_index]
    }
}
