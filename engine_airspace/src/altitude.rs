// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Engine/Airspace/AirspaceAltitude.hpp + AirspaceAltitude.cpp

use basis_core::AtmosphericPressure;
use engine_glide::AltitudeState;
use geo_core::AltitudeReference;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AirspaceAltitude {
    /// Höhe AMSL (m), nur gültig bei reference == MSL (bei AGL/STD abgeleiteter Ersatzwert).
    pub altitude: f64,
    /// Flugfläche (100 ft), nur bei STD.
    pub flight_level: f64,
    /// Höhe über Grund (m), nur bei AGL.
    pub altitude_above_terrain: f64,
    pub reference: AltitudeReference,
}

impl Default for AirspaceAltitude {
    /// Im Original uninitialisiert; hier 0 / MSL.
    fn default() -> Self {
        Self { altitude: 0.0, flight_level: 0.0, altitude_above_terrain: 0.0, reference: AltitudeReference::MSL }
    }
}

impl AirspaceAltitude {
    /// AirspaceAltitude.cpp: GetAltitude
    pub fn get_altitude(&self, state: &AltitudeState) -> f64 {
        if self.reference == AltitudeReference::AGL {
            self.altitude_above_terrain + (state.altitude - state.altitude_agl)
        } else {
            self.altitude
        }
    }

    pub fn is_above(&self, state: &AltitudeState, margin: f64) -> bool {
        self.get_altitude(state) >= state.altitude - margin
    }

    pub fn is_below(&self, state: &AltitudeState, margin: f64) -> bool {
        self.get_altitude(state) <= state.altitude + margin
            // Sonderfall: GND ist immer "unterhalb" des Flugzeugs
            || self.is_terrain()
    }

    pub fn is_terrain(&self) -> bool {
        self.reference == AltitudeReference::AGL && self.altitude_above_terrain <= 0.0
    }

    pub fn set_ground_level(&mut self, alt: f64) {
        if self.reference == AltitudeReference::AGL {
            self.altitude = self.altitude_above_terrain + alt;
        }
    }

    pub fn need_ground_level(&self) -> bool {
        self.reference == AltitudeReference::AGL
    }

    pub fn set_flight_level(&mut self, press: AtmosphericPressure) {
        const FL_FEET_TO_M: f64 = 30.48;
        if self.reference == AltitudeReference::STD {
            self.altitude = press.pressure_altitude_to_qnh_altitude(self.flight_level * FL_FEET_TO_M);
        }
    }

    /// static SortHighest: a.altitude > b.altitude
    pub fn sort_highest(a: &AirspaceAltitude, b: &AirspaceAltitude) -> bool {
        a.altitude > b.altitude
    }
}
