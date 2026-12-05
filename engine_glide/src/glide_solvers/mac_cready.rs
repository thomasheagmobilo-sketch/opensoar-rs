// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::FloatDuration;

use super::glide_polar::GlidePolar;
use super::glide_result::{GlideResult, Validity};
use super::glide_settings::GlideSettings;
use super::glide_state::GlideState;

struct MacCreadyVopt<'p, 't, 'm> {
    res: GlideResult,
    task: &'t GlideState,
    mac: &'m MacCready<'p>,
    allow_partial: bool,
    xmin: f64,
    xmax: f64,
}

impl<'p, 't, 'm> MacCreadyVopt<'p, 't, 'm> {
    fn new(
        task: &'t GlideState,
        mac: &'m MacCready<'p>,
        vmin: f64,
        vmax: f64,
        allow_partial: bool,
    ) -> Self {
        Self {
            res: GlideResult::blank(),
            task,
            mac,
            allow_partial,
            xmin: vmin,
            xmax: vmax,
        }
    }

    fn result(&mut self, v_init: f64) -> GlideResult {
        let v = self.find_min(v_init);
        self.mac.solve_glide(self.task, v, self.allow_partial)
    }
}

impl ZeroFinder for MacCreadyVopt<'_, '_, '_> {
    fn xmin(&self) -> f64 {
        self.xmin
    }

    fn xmax(&self) -> f64 {
        self.xmax
    }

    fn tolerance(&self) -> f64 {
        0.001
    }

    fn f(&mut self, v: f64) -> f64 {
        self.res = self.mac.solve_glide(self.task, v, self.allow_partial);
        if !self.res.is_ok() || self.res.vector.distance <= 0.0 {
            return 1000000.0;
        }

        self.res.height_glide * 1024.0 / self.res.vector.distance
    }
}

use math_core::ZeroFinder;

#[allow(dead_code)] // Teil der 1:1-Uebersetzung, ungenutzt in Rust
pub struct MacCready<'a> {
    settings: GlideSettings,
    glide_polar: &'a GlidePolar,
    cruise_efficiency: f64,
}

impl<'a> MacCready<'a> {
    pub fn new(
        settings: &GlideSettings,
        glide_polar: &'a GlidePolar,
        cruise_efficiency: f64,
    ) -> Self {
        Self {
            settings: *settings,
            glide_polar,
            cruise_efficiency,
        }
    }

    pub fn new_with_settings(settings: &GlideSettings, glide_polar: &'a GlidePolar) -> Self {
        Self::new(settings, glide_polar, glide_polar.get_cruise_efficiency())
    }

    pub fn solve_sink(&self, task: &GlideState, sink_rate: f64) -> GlideResult {
        self.solve_glide_with_sink_rate(task, self.glide_polar.get_v_best_ld(), sink_rate, false)
    }

    pub fn solve_sink_static(
        settings: &GlideSettings,
        glide_polar: &GlidePolar,
        task: &GlideState,
        sink_rate: f64,
    ) -> GlideResult {
        let mac = MacCready::new_with_settings(settings, glide_polar);
        mac.solve_sink(task, sink_rate)
    }

    pub fn solve_static(
        settings: &GlideSettings,
        glide_polar: &GlidePolar,
        task: &GlideState,
    ) -> GlideResult {
        let mac = MacCready::new_with_settings(settings, glide_polar);
        mac.solve(task)
    }

    pub fn solve_straight(&self, task: &GlideState) -> GlideResult {
        if !self.glide_polar.is_valid() {
            let mut result = GlideResult::blank();
            result.reset();
            return result;
        }

        if task.vector.distance <= 0.0 {
            return self.solve_vertical(task);
        }

        if self.glide_polar.get_mc() <= 0.0 {
            return self.optimise_glide(task, false);
        }

        self.solve_glide(task, self.glide_polar.get_v_best_ld(), false)
    }

    pub fn solve(&self, task: &GlideState) -> GlideResult {
        if !self.glide_polar.is_valid() {
            let mut result = GlideResult::blank();
            result.reset();
            return result;
        }

        if task.vector.distance <= 0.0 {
            return self.solve_vertical(task);
        }

        if self.glide_polar.get_mc() <= 0.0 {
            return self.optimise_glide(task, false);
        }

        if task.altitude_difference < 0.0 {
            return self.solve_cruise(task);
        }

        let mut result_fg = self.solve_glide(task, self.glide_polar.get_v_best_ld(), true);
        if result_fg.is_ok() && task.vector.distance - result_fg.vector.distance <= 0.0 {
            return result_fg;
        }

        let mut sub_task = task.clone();
        sub_task.vector.distance -= result_fg.vector.distance;
        sub_task.altitude_difference -= result_fg.height_glide;

        let result_cc = self.solve_cruise(&sub_task);
        result_fg.add(&result_cc);

        result_fg
    }

    pub fn solve_glide(
        &self,
        task: &GlideState,
        v_set: f64,
        allow_partial: bool,
    ) -> GlideResult {
        let sink_rate = self.glide_polar.sink_rate(v_set);
        self.solve_glide_with_sink_rate(task, v_set, sink_rate, allow_partial)
    }

    pub fn optimise_glide(&self, task: &GlideState, allow_partial: bool) -> GlideResult {

        let mut solver = MacCreadyVopt::new(
            task,
            self,
            self.glide_polar.get_v_min(),
            self.glide_polar.get_v_max(),
            allow_partial,
        );
        solver.result(self.glide_polar.get_v_min())
    }

    fn solve_vertical(&self, task: &GlideState) -> GlideResult {
        let mut result = GlideResult::new(task, self.glide_polar.get_v_best_ld());

        if task.altitude_difference >= 0.0 {
            result.pure_glide_height = 0.0;
            result.height_climb = 0.0;
            result.height_glide = 0.0;
            result.time_elapsed = 0.0;
            result.validity = Validity::OK;
            return result;
        }

        let v = self.glide_polar.get_v_best_ld() * self.cruise_efficiency;
        let denom1 = v - task.wind.norm;
        if denom1 <= 0.0 {
            result.validity = Validity::WIND_EXCESSIVE;
            return result;
        }

        let denom2 = self.glide_polar.get_mc() * denom1 - task.wind.norm;
        if denom2 <= 0.0 {
            result.validity = Validity::MACCREADY_INSUFFICIENT;
            return result;
        }

        let time_climb: FloatDuration = -task.altitude_difference * denom1 / denom2;
        let time_cruise = task.wind.norm * time_climb / denom1;

        result.pure_glide_height = 0.0;
        result.time_elapsed = time_cruise + time_climb;
        result.time_virtual = 0.0;
        result.height_climb = -task.altitude_difference;
        result.height_glide = 0.0;
        result.validity = Validity::OK;

        result
    }

    fn solve_cruise(&self, task: &GlideState) -> GlideResult {
        let mc_speed = self.glide_polar.get_v_best_ld();

        let mut result = GlideResult::new(task, mc_speed);

        let mc_sink_rate = self.glide_polar.get_s_best_ld();
        let mc = self.glide_polar.get_mc();
        let inv_mc = self.glide_polar.get_inv_mc();

        let rho = mc_sink_rate * inv_mc;
        let rho_plus_one = 1.0 + rho;
        let inv_rho_plus_one = 1.0 / rho_plus_one;

        let estimated_speed =
            task.calc_average_speed(mc_speed * self.cruise_efficiency * inv_rho_plus_one);
        if estimated_speed <= 0.0 {
            result.validity = Validity::WIND_EXCESSIVE;
            result.vector.distance = 0.0;
            return result;
        }

        let mut time_climb_drift: FloatDuration = 0.0;
        let mut distance_with_climb_drift = task.vector.distance;

        if task.altitude_difference < 0.0 {
            time_climb_drift = -task.altitude_difference * inv_mc;
            distance_with_climb_drift = task.drifted_distance(time_climb_drift);
        }

        let estimated_time: FloatDuration = distance_with_climb_drift / estimated_speed;
        let time_cruise = estimated_time * inv_rho_plus_one;
        let time_climb = time_cruise * rho + time_climb_drift;

        let sink_glide = time_cruise * mc_sink_rate;

        result.time_elapsed = estimated_time + time_climb_drift;
        result.time_virtual = 0.0;
        result.height_climb = time_climb * mc;
        result.height_glide = sink_glide;
        result.altitude_difference -= sink_glide;
        result.effective_wind_speed *= rho_plus_one;

        result.validity = Validity::OK;
        result.pure_glide_height = task.vector.distance
            / self
                .glide_polar
                .get_ld_over_ground_track(task.vector.bearing, task.wind);
        result.pure_glide_altitude_difference -= result.pure_glide_height;

        result
    }

    fn solve_glide_with_sink_rate(
        &self,
        task: &GlideState,
        v_set: f64,
        sink_rate: f64,
        allow_partial: bool,
    ) -> GlideResult {
        let mut result = GlideResult::new(task, v_set);

        let estimated_speed = task.calc_average_speed(v_set * self.cruise_efficiency);
        if estimated_speed <= 0.0 {
            result.validity = Validity::WIND_EXCESSIVE;
            result.vector.distance = 0.0;
            return result;
        }

        result.validity = Validity::OK;

        if allow_partial {
            let v_ndh = estimated_speed * task.altitude_difference;

            if sink_rate * task.vector.distance > v_ndh {
                if task.altitude_difference < 0.0 {
                    result.vector.distance = 0.0;
                } else {
                    result.vector.distance = v_ndh / sink_rate;
                }
            }
        }

        let time_cruise: FloatDuration = result.vector.distance / estimated_speed;
        result.time_elapsed = time_cruise;
        result.height_climb = 0.0;
        result.height_glide = time_cruise * sink_rate;
        result.pure_glide_height = result.height_glide;
        result.altitude_difference -= result.height_glide;
        result.pure_glide_altitude_difference -= result.pure_glide_height;

        result.time_virtual = result.height_glide * self.glide_polar.get_inv_mc();

        result
    }
}
