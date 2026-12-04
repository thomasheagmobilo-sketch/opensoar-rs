// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::AircraftState;

use super::glide_polar::GlidePolar;
use super::glide_result::GlideResult;

impl GlideResult {
    pub fn instant_speed(
        &self,
        aircraft: &AircraftState,
        leg: &GlideResult,
        glide_polar: &GlidePolar,
    ) -> f64 {
        instant_speed(self, aircraft, leg, glide_polar)
    }
}

pub fn instant_speed(
    result: &GlideResult,
    aircraft: &AircraftState,
    leg: &GlideResult,
    glide_polar: &GlidePolar,
) -> f64 {
    let v_a = (leg.vector.bearing - aircraft.track).cos() * aircraft.ground_speed;

    let d_mc = glide_polar.get_mc();
    if d_mc <= 0.0 {
        return v_a;
    }

    let d_v = glide_polar.get_v_best_ld();
    let d_s = glide_polar.get_s_best_ld();

    let mut rho_c = 0.0;
    let mut rho_g = 0.0;
    let omega = aircraft.vario / d_mc;
    if omega > 0.0 {
        let rho = d_s / d_mc;
        rho_g = omega / (omega + rho);
    } else {
        rho_c = omega / (omega - 1.0);
    }
    let rho_a = 1.0 - rho_c - rho_g;
    rho_a * v_a + rho_c * (-result.head_wind) + rho_g * (d_v - result.head_wind)
}
