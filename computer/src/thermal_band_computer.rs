// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Computer/ThermalBandComputer.{hpp,cpp}

use crate::state::{DerivedInfo, MoreData};
use engine_glide::thermal_band::thermal_encounter_band::ThermalEncounterBand;
use engine_glide::thermal_band::thermal_encounter_collection::ThermalEncounterCollection;
use nmea::validity::Validity;

pub struct ThermalBandComputer {
    pub last_vario_available: Validity,
    pub in_encounter: bool,
}

impl ThermalBandComputer {
    /// memset(0)
    pub fn zeroed() -> Self {
        Self { last_vario_available: Validity::default(), in_encounter: false }
    }

    pub fn reset(&mut self) {
        self.last_vario_available.clear();
        self.in_encounter = false;
    }

    pub fn compute(
        &mut self,
        basic: &MoreData,
        calculated: &DerivedInfo,
        teb: &mut ThermalEncounterBand,
        tec: &mut ThermalEncounterCollection,
    ) {
        if !basic.nav_altitude_available() {
            return;
        }

        let h_thermal = basic.nav_altitude;

        self.last_vario_available.fix_time_warp(&basic.brutto_vario_available, 300_000_000_000);

        if basic.brutto_vario_available.modified(&self.last_vario_available) {
            self.last_vario_available = basic.brutto_vario_available;

            // only do this if in circling mode
            if calculated.circling_info.circling {
                teb.add_sample(basic.time, h_thermal);
                self.in_encounter = true;
            } else if self.in_encounter {
                tec.merge(&teb.band);
                teb.reset();
                self.in_encounter = false;
            }
        }
    }
}
