// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use geo_core::{GeoVector, SpeedVector};
use math_core::{Angle, Quadratic, square};

use crate::{AircraftState, FloatDuration};

use super::glue_glide_state::glide_state_remaining;
use super::glue_glide_state::TaskPointLike;

#[derive(Clone, Debug)]
pub struct GlideState {
    pub vector: GeoVector,
    pub min_arrival_altitude: f64,
    pub wind: SpeedVector,
    pub altitude_difference: f64,
    pub effective_wind_angle: Angle,
    pub head_wind: f64,
    wind_speed_squared: f64,
}

impl GlideState {
    pub fn new(vector: GeoVector, htarget: f64, altitude: f64, wind: SpeedVector) -> Self {
        let mut result = Self {
            vector,
            min_arrival_altitude: htarget,
            wind: SpeedVector::zero(),
            altitude_difference: altitude - htarget,
            effective_wind_angle: Angle::zero(),
            head_wind: 0.0,
            wind_speed_squared: 0.0,
        };
        result.calc_speedups(wind);
        result
    }

    pub fn remaining<T: TaskPointLike>(tp: &T, aircraft: &AircraftState, min_h: f64) -> Self {
        glide_state_remaining(tp, aircraft, min_h)
    }

    pub fn calc_speedups(&mut self, wind: SpeedVector) {
        if wind.is_non_zero() {
            self.wind = wind;
            self.effective_wind_angle = wind.bearing.reciprocal() - self.vector.bearing;
            self.wind_speed_squared = square(wind.norm);
            self.head_wind = -wind.norm * self.effective_wind_angle.cos();
        } else {
            self.wind = SpeedVector::zero();
            self.effective_wind_angle = Angle::zero();
            self.head_wind = 0.0;
            self.wind_speed_squared = 0.0;
        }
    }

    pub fn calc_average_speed(&self, v_eff: f64) -> f64 {
        if self.wind.is_non_zero() {
            let q = Quadratic::new_b_c(
                2.0 * self.head_wind,
                self.wind_speed_squared - square(v_eff),
            );
            if q.check() {
                q.solution_max()
            } else {
                -1.0
            }
        } else {
            v_eff
        }
    }

    pub fn drifted_distance(&self, time: FloatDuration) -> f64 {
        if self.wind.is_zero() {
            return self.vector.distance;
        }

        let distance_wind = self.wind.norm * time;
        let sc_wind = self.wind.bearing.reciprocal().sin_cos();
        let sin_wind = sc_wind.0;
        let cos_wind = sc_wind.1;

        let distance_task = self.vector.distance;
        let sc_task = self.vector.bearing.sin_cos();
        let sin_task = sc_task.0;
        let cos_task = sc_task.1;

        let dx = distance_task * sin_task - distance_wind * sin_wind;
        let dy = distance_task * cos_task - distance_wind * cos_wind;

        dx.hypot(dy)
    }

    pub fn wind_speed_squared(&self) -> f64 {
        self.wind_speed_squared
    }
}
