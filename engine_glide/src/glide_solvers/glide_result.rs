// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use geo_core::GeoVector;
use math_core::Angle;

use crate::FloatDuration;

use super::glide_settings::GlideSettings;
use super::glide_state::GlideState;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(non_camel_case_types)] // Namen 1:1 zu C++-Enum
pub enum Validity {
    OK = 0,
    WIND_EXCESSIVE = 1,
    MACCREADY_INSUFFICIENT = 2,
    NO_SOLUTION = 3,
}

#[derive(Clone, Debug)]
pub struct GlideResult {
    pub head_wind: f64,
    pub v_opt: f64,
    pub start_altitude: f64,
    pub min_arrival_altitude: f64,
    pub vector: GeoVector,
    pub pure_glide_min_arrival_altitude: f64,
    pub pure_glide_height: f64,
    pub pure_glide_altitude_difference: f64,
    pub cruise_track_bearing: Angle,
    pub height_climb: f64,
    pub height_glide: f64,
    pub time_elapsed: FloatDuration,
    pub time_virtual: FloatDuration,
    pub altitude_difference: f64,
    pub effective_wind_speed: f64,
    pub effective_wind_angle: Angle,
    pub validity: Validity,
}

impl GlideResult {
    pub fn blank() -> Self {
        Self {
            head_wind: 0.0,
            v_opt: 0.0,
            start_altitude: 0.0,
            min_arrival_altitude: 0.0,
            vector: GeoVector::zero(),
            pure_glide_min_arrival_altitude: 0.0,
            pure_glide_height: 0.0,
            pure_glide_altitude_difference: 0.0,
            cruise_track_bearing: Angle::zero(),
            height_climb: 0.0,
            height_glide: 0.0,
            time_elapsed: 0.0,
            time_virtual: 0.0,
            altitude_difference: 0.0,
            effective_wind_speed: 0.0,
            effective_wind_angle: Angle::zero(),
            validity: Validity::NO_SOLUTION,
        }
    }

    pub fn new(task: &GlideState, v: f64) -> Self {
        Self {
            head_wind: task.head_wind,
            v_opt: v,
            start_altitude: task.min_arrival_altitude + task.altitude_difference,
            min_arrival_altitude: task.min_arrival_altitude,
            vector: task.vector,
            pure_glide_min_arrival_altitude: task.min_arrival_altitude,
            pure_glide_height: 0.0,
            pure_glide_altitude_difference: task.altitude_difference,
            cruise_track_bearing: Angle::zero(),
            height_climb: 0.0,
            height_glide: 0.0,
            time_elapsed: 0.0,
            time_virtual: 0.0,
            altitude_difference: task.altitude_difference,
            effective_wind_speed: task.wind.norm,
            effective_wind_angle: task.effective_wind_angle,
            validity: Validity::NO_SOLUTION,
        }
    }

    pub fn is_defined(&self) -> bool {
        self.validity != Validity::NO_SOLUTION
    }

    pub fn calc_deferred(&mut self) {
        self.calc_cruise_bearing();
    }

    pub fn is_final_glide(&self) -> bool {
        self.is_ok() && self.altitude_difference >= 0.0 && self.height_climb <= 0.0
    }

    pub fn is_ok(&self) -> bool {
        self.validity == Validity::OK
    }

    pub fn is_achievable(&self) -> bool {
        self.is_ok()
    }

    pub fn get_required_altitude(&self) -> f64 {
        self.pure_glide_min_arrival_altitude + self.pure_glide_height
    }

    pub fn get_start_altitude(&self) -> f64 {
        self.get_required_altitude() + self.altitude_difference
    }

    pub fn get_arrival_altitude(&self, start_altitude: f64) -> f64 {
        start_altitude - self.pure_glide_height
    }

    pub fn get_arrival_altitude_self(&self) -> f64 {
        self.get_arrival_altitude(self.get_start_altitude())
    }

    pub fn get_required_altitude_with_drift(&self) -> f64 {
        self.min_arrival_altitude + self.height_glide
    }

    pub fn get_arrival_altitude_with_drift(&self, start_altitude: f64) -> f64 {
        start_altitude - self.height_glide
    }

    pub fn get_pure_glide_altitude_difference(&self, start_altitude: f64) -> f64 {
        start_altitude - self.get_required_altitude()
    }

    pub fn select_altitude_difference(&self, settings: &GlideSettings) -> f64 {
        if settings.predict_wind_drift {
            self.altitude_difference
        } else {
            self.pure_glide_altitude_difference
        }
    }

    pub fn add(&mut self, s2: &GlideResult) {
        if s2.validity as u8 > self.validity as u8 {
            self.validity = s2.validity;
        }

        if !self.is_defined() {
            return;
        }

        self.vector.distance += s2.vector.distance;

        if !self.is_ok() {
            return;
        }

        if s2.get_required_altitude_with_drift() < self.min_arrival_altitude {
            self.min_arrival_altitude = s2.get_arrival_altitude_with_drift(self.min_arrival_altitude);
        } else {
            self.altitude_difference -=
                s2.get_required_altitude_with_drift() - self.min_arrival_altitude;
            self.min_arrival_altitude = s2.min_arrival_altitude;
        }

        if s2.get_required_altitude() < self.pure_glide_min_arrival_altitude {
            self.pure_glide_min_arrival_altitude =
                s2.get_arrival_altitude(self.pure_glide_min_arrival_altitude);
        } else {
            self.pure_glide_altitude_difference -=
                s2.get_required_altitude() - self.pure_glide_min_arrival_altitude;
            self.pure_glide_min_arrival_altitude = s2.pure_glide_min_arrival_altitude;
        }

        self.pure_glide_height += s2.pure_glide_height;
        self.time_elapsed += s2.time_elapsed;
        self.height_glide += s2.height_glide;
        self.height_climb += s2.height_climb;
        self.time_virtual += s2.time_virtual;
    }

    pub fn glide_angle_ground(&self) -> f64 {
        if self.vector.distance > 0.0 {
            self.pure_glide_height / self.vector.distance
        } else {
            1000.0
        }
    }

    pub fn destination_angle_ground(&self) -> f64 {
        if self.vector.distance > 0.0 {
            (self.altitude_difference + self.pure_glide_height) / self.vector.distance
        } else {
            1000.0
        }
    }

    pub fn reset(&mut self) {
        self.validity = Validity::NO_SOLUTION;
    }

    pub fn calc_cruise_bearing(&mut self) {
        if !self.is_ok() {
            return;
        }

        self.cruise_track_bearing = self.vector.bearing;
        if self.effective_wind_speed <= 0.0 {
            return;
        }

        let sintheta = self.effective_wind_angle.sin();
        if sintheta == 0.0 {
            return;
        }

        self.cruise_track_bearing -=
            Angle::asin(sintheta * self.effective_wind_speed / self.v_opt).half();
    }
}
