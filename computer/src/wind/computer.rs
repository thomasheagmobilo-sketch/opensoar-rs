// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Computer/Wind/Computer.{hpp,cpp} (WindComputer)

use super::circling_wind::CirclingWind;
use super::store::WindStore;
use super::wind_ekf_glue::WindEkfGlue;
use crate::settings::WindSettings;
use crate::state::{DerivedInfo, MoreData, WindSource};
use engine_glide::glide_solvers::glide_polar::GlidePolar;
use nmea::info::NmeaInfo;

#[derive(Clone)]
pub struct WindComputer {
    pub circling_wind: CirclingWind,
    pub wind_ekf: WindEkfGlue,
    pub wind_store: WindStore,
    pub ekf_active: bool,
}

fn get_v_takeoff_fallback(glide_polar: &GlidePolar) -> f64 {
    if glide_polar.is_valid() {
        glide_polar.get_v_takeoff()
    } else {
        // if there's no valid polar, assume 10 m/s (36 km/h); that's an
        // arbitrary value, but better than nothing
        10.0
    }
}

impl WindComputer {
    /// memset(0), danach reset() (wie in der App durch ComputerSettings/Reset)
    pub fn zeroed() -> Self {
        Self {
            circling_wind: CirclingWind::zeroed(),
            wind_ekf: WindEkfGlue::zeroed(),
            wind_store: WindStore::zeroed(),
            ekf_active: false,
        }
    }

    pub fn reset(&mut self) {
        self.circling_wind.reset();
        self.wind_ekf.reset();
        self.wind_store.reset();
        self.ekf_active = false;
    }

    pub fn compute(&mut self, settings: &WindSettings, glide_polar: &GlidePolar, basic: &MoreData, calculated: &mut DerivedInfo) {
        if !settings.is_auto_wind_enabled() {
            calculated.estimated_wind_available.clear();
            return;
        }

        if !calculated.flight.flying {
            return;
        }

        if settings.circling_wind_enabled() {
            let result = self.circling_wind.new_sample(basic, &calculated.circling_info);
            if result.is_valid() {
                self.wind_store.slot_measurement(basic, result.wind, result.quality);
            }
        }

        if settings.zig_zag_wind_enabled() && basic.airspeed_available.is_valid() && basic.airspeed_real {
            if basic.true_airspeed > get_v_takeoff_fallback(glide_polar) {
                let result = self.wind_ekf.update(basic, calculated);
                if result.quality > 0 {
                    self.wind_store.slot_measurement(basic, result.wind, result.quality as u32);

                    // skip WindStore if EKF is used because EKF is already filtered;
                    // the EKF wind vector is still stored for the analysis dialog
                    calculated.estimated_wind = result.wind;
                    calculated.estimated_wind_available.update(basic.clock);
                    self.ekf_active = true;
                }
            }
        } else {
            // EKF cannot be used without airspeed
            self.ekf_active = false;
        }

        // skip WindStore?
        if !self.ekf_active {
            self.wind_store.slot_altitude(basic, calculated);
        }
    }

    pub fn compute_head_wind(&self, basic: &NmeaInfo, info: &mut DerivedInfo) {
        if info.wind_available.is_valid() {
            // If any wind information available
            // .. calculate headwind from given wind information
            info.head_wind = (info.wind.bearing - basic.attitude.heading).fastcosine() * info.wind.norm;
            info.head_wind_available.update(basic.clock);
        } else {
            // No information available that let us calculate the head wind
            info.head_wind_available.clear();
        }
    }

    pub fn select(&self, settings: &WindSettings, basic: &NmeaInfo, calculated: &mut DerivedInfo) {
        if calculated.estimated_wind_available.modified(&settings.manual_wind_available) {
            // auto wind when available and newer than manual wind
            calculated.wind = calculated.estimated_wind;
            calculated.wind_available = calculated.estimated_wind_available;
            calculated.wind_source = if self.ekf_active { WindSource::Ekf } else { WindSource::Circling };
        } else if settings.external_wind && basic.external_wind_available.modified(&settings.manual_wind_available) {
            // external wind available
            calculated.wind = basic.external_wind;
            calculated.wind_available = basic.external_wind_available;
            calculated.wind_source = WindSource::External;
        } else if settings.manual_wind_available.is_valid() {
            // wind was set manually
            calculated.wind = settings.manual_wind;
            calculated.wind_available = settings.manual_wind_available;
            calculated.wind_source = WindSource::Manual;
        } else {
            // no wind available
            calculated.wind_available.clear();
            calculated.wind_source = WindSource::None;
        }
    }
}
