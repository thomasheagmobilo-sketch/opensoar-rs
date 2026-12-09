// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Computer/CuComputer.cpp/.hpp

use crate::settings::ComputerSettings;
use crate::state::DerivedInfo;
use basis_core::atmosphere::cu_sonde::{CuSonde, Measurement};
use nmea::info::NmeaInfo;

pub struct CuComputer {
    pub cu_sonde: CuSonde,
}

impl Default for CuComputer {
    fn default() -> Self {
        Self::new()
    }
}

impl CuComputer {
    pub fn new() -> Self {
        Self { cu_sonde: CuSonde::new() }
    }

    pub fn reset(&mut self) {
        self.cu_sonde.reset();
    }

    pub fn compute(&mut self, basic: &NmeaInfo, calculated: &DerivedInfo, settings: &ComputerSettings) {
        self.cu_sonde.set_forecast_temperature(settings.forecast_temperature);

        // CuSonde::UpdateMeasurements(basic, calculated) liest diese Felder
        let m = Measurement {
            flying: calculated.flight.flying,
            temperature_available: basic.temperature_available,
            temperature: basic.temperature,
            humidity_available: basic.humidity_available,
            humidity: basic.humidity,
            any_altitude: basic.get_any_altitude(),
            altitude_agl: calculated.terrain.altitude_agl,
        };
        self.cu_sonde.update_measurements(&m);
    }
}
