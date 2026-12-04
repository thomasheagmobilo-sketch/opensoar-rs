// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Engine/Airspace/AirspaceInterceptSolution.hpp

use engine_glide::FloatDuration;
use geo_core::GeoPoint;

/// Felder ohne Vorgabewert im Original (location, altitude) sind hier mit 0 belegt; nur lesen, wenn is_valid().
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AirspaceInterceptSolution {
    pub location: GeoPoint,
    pub distance: f64,
    pub altitude: f64,
    pub elapsed_time: FloatDuration,
}

impl AirspaceInterceptSolution {
    pub fn invalid() -> Self {
        Self { location: GeoPoint::zero(), distance: -1.0, altitude: 0.0, elapsed_time: -1.0 }
    }

    pub fn set_invalid(&mut self) {
        self.distance = -1.0;
        self.elapsed_time = -1.0;
    }

    pub fn is_valid(&self) -> bool {
        self.elapsed_time >= 0.0
    }

    pub fn is_earlier_than(&self, other: &AirspaceInterceptSolution) -> bool {
        self.is_valid() && (!other.is_valid() || self.elapsed_time < other.elapsed_time)
    }
}
