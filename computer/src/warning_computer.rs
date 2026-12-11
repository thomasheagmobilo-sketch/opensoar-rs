// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Computer/WarningComputer.{hpp,cpp}. ProtectedAirspaceWarningManager (Mutex/Lease) entfällt.
//! Airspaces::SetFlightLevels/SetActivity nehmen \`&self\` (Cell), weil der Manager dieselben
//! Airspaces hält (im Original: Referenz auf dasselbe Objekt).

use basis_core::time::delta_time::DeltaTime;
use engine_airspace::activity::AirspaceActivity;
use engine_airspace::airspaces::Airspaces;
use engine_airspace::warning_config::AirspaceWarningConfig;
use engine_airspace::warning_manager::AirspaceWarningManager;

use crate::aircraft::to_aircraft_state;
use crate::settings::ComputerSettings;
use crate::state::{AirspaceWarningsInfo, DerivedInfo, MoreData};

pub struct WarningComputer<'a> {
    delta_time: DeltaTime,
    airspaces: &'a Airspaces,
    manager: AirspaceWarningManager<'a>,
    initialised: bool,
}

impl<'a> WarningComputer<'a> {
    pub fn new(config: &AirspaceWarningConfig, airspaces: &'a Airspaces) -> Self {
        Self {
            delta_time: DeltaTime::new(),
            airspaces,
            manager: AirspaceWarningManager::new(config, airspaces),
            // im Original nicht initialisiert (Reset() setzt es vor der Nutzung)
            initialised: false,
        }
    }

    pub fn get_manager(&self) -> &AirspaceWarningManager<'a> {
        &self.manager
    }

    pub fn get_manager_mut(&mut self) -> &mut AirspaceWarningManager<'a> {
        &mut self.manager
    }

    pub fn reset(&mut self) {
        self.delta_time.reset();
        self.initialised = false;
    }

    pub fn update(
        &mut self,
        settings_computer: &ComputerSettings,
        basic: &MoreData,
        calculated: &DerivedInfo,
        result: &mut AirspaceWarningsInfo,
    ) {
        if !basic.time_available.is_valid() {
            return;
        }

        let dt = self.delta_time.update(basic.time, 1.0, 20.0);
        if dt < 0.0 {
            // time warp
            self.reset();
        }

        if dt <= 0.0 {
            return;
        }

        self.airspaces.set_flight_levels(settings_computer.pressure);

        let day = AirspaceActivity::from_day_of_week(calculated.date_time_local.date.day_of_week);
        self.airspaces.set_activity(day);

        if !settings_computer.airspace.enable_warnings
            || !basic.location_available.is_valid()
            || !basic.nav_altitude_available()
        {
            if self.initialised {
                self.initialised = false;
                self.manager.clear();
            }
            return;
        }

        let as_ = to_aircraft_state(basic, calculated);

        self.manager.set_config(&settings_computer.airspace.warnings);

        if !self.initialised {
            self.initialised = true;
            self.manager.reset(&as_);
        }

        // round<duration<unsigned>>(dt): auf ganze Sekunden, Halbwerte zur geraden Zahl
        if self.manager.update(
            &as_,
            &settings_computer.polar.glide_polar_task,
            &calculated.task_stats,
            calculated.circling_info.circling,
            dt.round_ties_even() as u32,
        ) {
            result.latest.update(basic.clock);
        }
    }
}
