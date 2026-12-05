// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use geo_core::GeoVector;
use math_core::{Angle, DiffFilter, Filter};

use crate::{AircraftState, FloatDuration};

const MACH_1: f64 = 343.0;

pub struct AircraftStateFilter {
    x_diff_filter: DiffFilter,
    y_diff_filter: DiffFilter,
    alt_diff_filter: DiffFilter,
    x_low_pass: Filter,
    y_low_pass: Filter,
    alt_low_pass: Filter,
    last_state: AircraftState,
    x: f64,
    y: f64,
    v_x: f64,
    v_y: f64,
    v_alt: f64,
}

impl AircraftStateFilter {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self {
            x_diff_filter: DiffFilter::new(),
            y_diff_filter: DiffFilter::new(),
            alt_diff_filter: DiffFilter::new(),
            x_low_pass: Filter::new(),
            y_low_pass: Filter::new(),
            alt_low_pass: Filter::new(),
            last_state: AircraftState::blank(),
            x: 0.0,
            y: 0.0,
            v_x: 0.0,
            v_y: 0.0,
            v_alt: 0.0,
        }
    }

    pub fn with_cutoff_wavelength(cutoff_wavelength: f64) -> Self {
        Self {
            x_diff_filter: DiffFilter::with_default(0.0),
            y_diff_filter: DiffFilter::with_default(0.0),
            alt_diff_filter: DiffFilter::with_default(0.0),
            x_low_pass: Filter::with_params(cutoff_wavelength, true),
            y_low_pass: Filter::with_params(cutoff_wavelength, true),
            alt_low_pass: Filter::with_params(cutoff_wavelength, true),
            last_state: AircraftState::blank(),
            x: 0.0,
            y: 0.0,
            v_x: 0.0,
            v_y: 0.0,
            v_alt: 0.0,
        }
    }

    pub fn reset(&mut self, state: &AircraftState) {
        self.last_state = *state;
        self.x = 0.0;
        self.y = 0.0;
        self.v_x = 0.0;
        self.v_y = 0.0;
        self.v_alt = 0.0;
        self.x_low_pass.reset(0.0);
        self.y_low_pass.reset(0.0);
        self.alt_low_pass.reset(0.0);
        self.x_diff_filter.reset(self.x, 0.0);
        self.y_diff_filter.reset(self.y, 0.0);
        self.alt_diff_filter.reset(state.altitude, 0.0);
    }

    #[allow(clippy::manual_range_contains)] // bitgleich zu C++: NaN-Verhalten von x<a||x>b
    pub fn update(&mut self, state: &AircraftState) {
        let dt = state.time - self.last_state.time;

        if dt < 0.0 || dt > 60.0 {
            self.reset(state);
            return;
        }

        if dt <= 0.0 {
            return;
        }

        let vec = GeoVector::from_points(&self.last_state.location, &state.location);

        if vec.distance > 1000.0 || vec.distance / dt > MACH_1 {
            self.reset(state);
            return;
        }

        self.x += vec.bearing.sin() * vec.distance;
        self.y += vec.bearing.cos() * vec.distance;

        let dx = self.x_diff_filter.update(self.x);
        self.v_x = self.x_low_pass.update(dx);
        let dy = self.y_diff_filter.update(self.y);
        self.v_y = self.y_low_pass.update(dy);
        let d_alt = self.alt_diff_filter.update(state.altitude);
        self.v_alt = self.alt_low_pass.update(d_alt);

        self.last_state = *state;
    }

    pub fn design(&mut self, cutoff_wavelength: FloatDuration) -> bool {
        let mut ok = true;
        ok &= self.x_low_pass.design(cutoff_wavelength, true);
        ok &= self.y_low_pass.design(cutoff_wavelength, true);
        ok &= self.alt_low_pass.design(cutoff_wavelength, true);
        ok
    }

    pub fn get_speed(&self) -> f64 {
        self.v_x.hypot(self.v_y)
    }

    pub fn get_bearing(&self) -> Angle {
        Angle::from_xy(self.v_y, self.v_x).as_bearing()
    }

    pub fn get_climb_rate(&self) -> f64 {
        self.v_alt
    }

    pub fn get_predicted_state(&self, in_time: FloatDuration) -> AircraftState {
        let mut state_next = self.last_state;
        state_next.ground_speed = self.get_speed();
        state_next.vario = self.get_climb_rate();
        state_next.altitude = self.last_state.altitude + state_next.vario * in_time;
        state_next.location = GeoVector::new(
            state_next.ground_speed * in_time,
            self.get_bearing(),
        )
        .end_point(&self.last_state.location);
        state_next
    }
}

