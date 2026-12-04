// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use basis_core::TimeStamp;
use geo_core::{GeoPoint, GeoVector, SpeedVector};
use math_core::Angle;

use crate::FloatDuration;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpeedState {
    pub ground_speed: f64,
    pub true_airspeed: f64,
}


#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AltitudeState {
    pub altitude: f64,
    pub working_band_fraction: f64,
    pub altitude_agl: f64,
}


#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VarioState {
    pub vario: f64,
    pub netto_vario: f64,
}


#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AircraftState {
    pub altitude: f64,
    pub working_band_fraction: f64,
    pub altitude_agl: f64,
    pub ground_speed: f64,
    pub true_airspeed: f64,
    pub vario: f64,
    pub netto_vario: f64,
    pub time: TimeStamp,
    pub location: GeoPoint,
    pub track: Angle,
    pub g_load: f64,
    pub wind: SpeedVector,
    pub flying: bool,
}

impl AircraftState {
    pub const fn blank() -> Self {
        Self {
            altitude: 0.0,
            working_band_fraction: 0.0,
            altitude_agl: 0.0,
            ground_speed: 0.0,
            true_airspeed: 0.0,
            vario: 0.0,
            netto_vario: 0.0,
            time: TimeStamp::undefined(),
            location: GeoPoint::invalid(),
            track: Angle::zero(),
            g_load: 1.0,
            wind: SpeedVector::zero(),
            flying: false,
        }
    }

    pub const fn has_time(&self) -> bool {
        self.time.is_defined()
    }

    pub const fn reset_time(&mut self) {
        self.time = TimeStamp::undefined();
    }

    pub fn reset(&mut self) {
        self.altitude = 0.0;
        self.working_band_fraction = 0.0;
        self.altitude_agl = 0.0;
        self.true_airspeed = 0.0;
        self.ground_speed = 0.0;
        self.netto_vario = 0.0;
        self.vario = 0.0;
        self.reset_time();
        self.location.set_invalid();
        self.track = Angle::zero();
        self.g_load = 1.0;
        self.wind = SpeedVector::zero();
        self.flying = false;
    }

    pub fn get_predicted_state(&self, in_time: FloatDuration) -> Self {
        let mut state_next = *self;
        let vec = GeoVector::new(self.ground_speed * in_time, self.track);
        state_next.location = vec.end_point(&self.location);
        state_next.altitude += self.vario * in_time;
        state_next
    }
}
