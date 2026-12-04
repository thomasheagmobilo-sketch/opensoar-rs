// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use geo_core::{GeoPoint, GeoVector};

use crate::AircraftState;

use super::glide_state::GlideState;

pub trait TaskPointLike {
    fn vector_remaining(&self, location: GeoPoint) -> GeoVector;
    fn elevation(&self) -> f64;
}

pub fn glide_state_remaining<T: TaskPointLike>(
    tp: &T,
    aircraft: &AircraftState,
    min_h: f64,
) -> GlideState {

    let elevation = tp.elevation();
    let min_arrival_altitude = if min_h < elevation { elevation } else { min_h };

    GlideState::new(
        tp.vector_remaining(aircraft.location),
        min_arrival_altitude,
        aircraft.altitude,
        aircraft.wind,
    )
}
