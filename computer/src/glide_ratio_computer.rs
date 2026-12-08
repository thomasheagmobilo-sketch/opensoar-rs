// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Computer/GlideRatioComputer.cpp/.hpp

use crate::glide_ratio_calculator::{GlideRatioCalculator, update_gr};
use crate::settings::ComputerSettings;
use crate::state::{DerivedInfo, INVALID_GR, MoreData, VarioInfo};
use geo_core::GeoPoint;
use nmea::validity::Validity;

pub struct GlideRatioComputer {
    pub gr_calculator_initialised: bool,
    pub gr_calculator: GlideRatioCalculator,
    pub last_location: GeoPoint,
    pub last_altitude: f64,
    pub last_location_available: Validity,
}

impl GlideRatioComputer {
    /// Wie C++ nach memset(0).
    pub fn zeroed() -> Self {
        Self {
            gr_calculator_initialised: false,
            gr_calculator: GlideRatioCalculator::zeroed(),
            last_location: GeoPoint::zero(),
            last_altitude: 0.0,
            last_location_available: Validity::default(),
        }
    }

    pub fn reset(&mut self) {
        self.gr_calculator_initialised = false;
        self.last_location_available.clear();
    }

    pub fn compute(
        &mut self,
        basic: &MoreData,
        calculated: &DerivedInfo,
        vario_info: &mut VarioInfo,
        settings: &ComputerSettings,
    ) {
        if !basic.nav_altitude_available() {
            self.reset();
            vario_info.gr = INVALID_GR;
            vario_info.average_gr = 0.0;
            return;
        }

        if !self.last_location_available.is_valid() {
            // zwei aufeinanderfolgende gültige Positionen nötig
            self.reset();
            vario_info.gr = INVALID_GR;
            vario_info.average_gr = 0.0;

            self.last_location = basic.location;
            self.last_location_available = basic.location_available;
            self.last_altitude = basic.nav_altitude;
            return;
        }

        if !basic.location_available.modified(&self.last_location_available) {
            return;
        }

        let distance_flown = basic.location.distance_s(&self.last_location);

        // Gleitzahl über Grund
        vario_info.gr = update_gr(vario_info.gr, distance_flown, self.last_altitude - basic.nav_altitude, 0.1);

        if calculated.flight.flying && !calculated.circling_info.circling {
            if !self.gr_calculator_initialised {
                self.gr_calculator_initialised = true;
                self.gr_calculator.initialize(settings);
            }

            self.gr_calculator.add(distance_flown as i32 as u32, basic.nav_altitude as i32);
            vario_info.average_gr = self.gr_calculator.calculate();
        } else {
            self.gr_calculator_initialised = false;
        }

        self.last_location = basic.location;
        self.last_location_available = basic.location_available;
        self.last_altitude = basic.nav_altitude;
    }
}
