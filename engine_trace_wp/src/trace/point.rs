// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Übersetzung von Engine/Trace/Point.{hpp,cpp}
//! NICHT ÜBERSETZT: `TracePoint(const MoreData&)` (MoreData existiert im Rust-Port nicht).

use basis_core::{RoughAltitude, RoughVSpeed, TimeStamp};
use engine_glide::navigation::aircraft::AircraftState;
use geo_core::flat::FlatProjection;
use geo_core::{GeoPoint, SearchPoint};
use math_core::sigmoid;
use std::ops::{Deref, DerefMut};

/// std::chrono::duration<unsigned>: Sekunden als u32
pub type Time = u32;

/// TracePoint::INVALID_TIME = Time::max()
pub const INVALID_TIME: Time = u32::MAX;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TracePoint {
    pub search_point: SearchPoint,
    pub time: Time,
    pub altitude: RoughAltitude,
    pub vario: RoughVSpeed,
    pub engine_noise_level: u16,
    pub drift_factor: u16,
}

impl Deref for TracePoint {
    type Target = SearchPoint;
    fn deref(&self) -> &SearchPoint {
        &self.search_point
    }
}

impl DerefMut for TracePoint {
    fn deref_mut(&mut self) -> &mut SearchPoint {
        &mut self.search_point
    }
}

impl Default for TracePoint {
    /// `TracePoint() = default` (im Original uninitialisiert; hier null)
    fn default() -> Self {
        Self {
            search_point: SearchPoint::default(),
            time: 0,
            altitude: RoughAltitude::new(0),
            vario: RoughVSpeed::new(0.0),
            engine_noise_level: 0,
            drift_factor: 0,
        }
    }
}

impl TracePoint {
    /// Template-Konstruktor mit bereits gerundeten Rough-Werten
    pub fn new(
        location: GeoPoint,
        time: Time,
        altitude: RoughAltitude,
        vario: RoughVSpeed,
        drift_factor: u32,
    ) -> Self {
        Self {
            search_point: SearchPoint::new(location),
            time,
            altitude,
            vario,
            engine_noise_level: 0,
            drift_factor: drift_factor as u16,
        }
    }

    /// Template-Konstruktor mit A = V = double
    pub fn new_f64(location: GeoPoint, time: Time, altitude: f64, vario: f64, drift_factor: u32) -> Self {
        Self::new(location, time, RoughAltitude::from_double(altitude), RoughVSpeed::new(vario), drift_factor)
    }

    /// `explicit TracePoint(const AircraftState &state)`
    pub fn from_aircraft_state(state: &AircraftState) -> Self {
        Self {
            search_point: SearchPoint::new(state.location),
            time: state.time.to_duration() as u32,
            altitude: RoughAltitude::from_double(state.altitude),
            vario: RoughVSpeed::new(state.netto_vario),
            engine_noise_level: 0,
            drift_factor: ((sigmoid(state.altitude_agl / 100.0) * 256.0) as u32) as u16,
        }
    }

    pub fn invalid() -> Self {
        let mut point = Self::default();
        point.clear();
        point.search_point.set_invalid();
        point
    }

    pub fn clear(&mut self) {
        self.time = INVALID_TIME;
    }

    pub const fn is_defined(&self) -> bool {
        self.time != INVALID_TIME
    }

    pub const fn get_time(&self) -> Time {
        self.time
    }

    pub const fn is_older_than(&self, other: &TracePoint) -> bool {
        self.time < other.time
    }

    pub const fn is_newer_than(&self, other: &TracePoint) -> bool {
        self.time > other.time
    }

    pub fn delta_time(&self, previous: &TracePoint) -> Time {
        debug_assert!(!self.is_older_than(previous)); // Original: assert (bei NDEBUG weg); Zeitsprung <180 s rueckwaerts mit Unterlauf von time-10 erreicht dies
        self.time.wrapping_sub(previous.time)
    }

    pub fn calculate_drift(&self, now: TimeStamp) -> f64 {
        let dt = now.to_duration() - (self.time as f64);
        dt * (self.drift_factor as f64) / 256.0
    }

    pub fn get_altitude(&self) -> f64 {
        self.altitude.as_double()
    }

    pub const fn get_engine_noise_level(&self) -> u32 {
        self.engine_noise_level as u32
    }

    pub fn get_integer_altitude(&self) -> i32 {
        self.altitude.as_int()
    }

    pub fn get_vario(&self) -> f64 {
        self.vario.as_double()
    }

    pub fn get_location(&self) -> GeoPoint {
        self.search_point.location
    }

    pub fn project(&mut self, projection: &FlatProjection) {
        self.search_point.project(projection);
    }
}
