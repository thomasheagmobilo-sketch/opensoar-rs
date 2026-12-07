// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! `Replay/AircraftSim.cpp/.hpp`

use basis_core::TimeStamp;
use engine_glide::{AircraftState, FloatDuration};
use geo_core::{GeoPoint, GeoVector};
use math_core::Angle;

pub struct AircraftSim {
    state: AircraftState,
    state_last: AircraftState,
}

impl Default for AircraftSim {
    fn default() -> Self {
        Self::new()
    }
}

impl AircraftSim {
    /// Das C++-Objekt hat keinen Konstruktor (Zustand uninitialisiert, `Start` setzt ihn); hier ein definierter Anfang.
    pub fn new() -> Self {
        Self { state: AircraftState::blank(), state_last: AircraftState::blank() }
    }

    pub fn get_state(&self) -> &AircraftState {
        &self.state
    }

    pub fn get_last_state(&self) -> &AircraftState {
        &self.state_last
    }

    pub fn get_state_mut(&mut self) -> &mut AircraftState {
        &mut self.state
    }

    pub fn get_time(&self) -> TimeStamp {
        self.state.time
    }

    pub fn start(&mut self, location_start: &GeoPoint, location_last: &GeoPoint, altitude: f64) {
        self.state.reset();
        self.state.location = *location_start;
        self.state.altitude = altitude;
        self.state.time = TimeStamp::new(0.0);
        self.state.wind.norm = 0.0;
        self.state.wind.bearing = Angle::zero();
        self.state.ground_speed = 16.0;
        self.state_last = self.state;
        self.state_last.location = *location_last;
        // start with aircraft moving since this isn't a real replay (no time on ground)
        self.state.flying = true;
    }

    pub fn set_wind(&mut self, speed: f64, direction: Angle) {
        self.state.wind.norm = speed;
        self.state.wind.bearing = direction;
    }

    fn get_end_point(&self, heading: Angle, timestep: FloatDuration) -> GeoPoint {
        let reference = GeoVector::new(self.state.true_airspeed * timestep, heading).end_point(&self.state.location);
        GeoVector::new(self.state.wind.norm * timestep, self.state.wind.bearing + Angle::half_circle())
            .end_point(&reference)
    }

    fn integrate(&mut self, heading: Angle, timestep: FloatDuration) {
        let v = self.get_end_point(heading, timestep);
        self.state.track = self.state.location.bearing(&v);
        self.state.ground_speed = v.distance_s(&self.state.location) / timestep;
        self.state.location = v;
        self.state.altitude += self.state.vario * timestep;
        self.state.time += timestep;
    }

    /// `timestep` im Original mit Vorgabe 1 s.
    pub fn update(&mut self, heading: Angle, timestep: FloatDuration) -> bool {
        self.state_last = self.state;
        self.integrate(heading, timestep);
        true
    }
}
