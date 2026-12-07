// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Computer/AutoQNH.cpp/.hpp

use crate::settings::ComputerSettings;
use crate::state::DerivedInfo;
use basis_core::AtmosphericPressure;
use engine_trace_wp::waypoint::Waypoints;
use nmea::info::NmeaInfo;

pub struct AutoQnh {
    qnh_time: u32,
    pub countdown_autoqnh: u32,
}

impl AutoQnh {
    pub fn new(qnh_time: u32) -> Self {
        Self { qnh_time, countdown_autoqnh: qnh_time }
    }

    fn is_finished(&self) -> bool {
        self.countdown_autoqnh > self.qnh_time
    }

    pub fn countdown(&self) -> u32 {
        self.countdown_autoqnh
    }

    pub fn process(
        &mut self,
        basic: &NmeaInfo,
        calculated: &mut DerivedInfo,
        settings_computer: &ComputerSettings,
        way_points: &Waypoints,
    ) {
        if !calculated.flight.on_ground // muss am Boden sein
            || self.is_finished() // nur einmal
            || !basic.location_available.is_valid() // Ablehnen ohne GPS-Fix
            || !basic.static_pressure_available.is_valid() // Ablehnen ohne Druck
            || settings_computer.pressure_available.is_valid() // Ablehnen, wenn QNH bekannt
        {
            if !self.is_finished() {
                self.reset(); // neu starten, falls noch nicht erledigt
            }
            return;
        }

        if !self.is_finished() {
            self.countdown_autoqnh = self.countdown_autoqnh.wrapping_sub(1);
        }

        if self.countdown_autoqnh == 0 {
            if self.calculate_qnh(basic, calculated, way_points) {
                self.countdown_autoqnh = u32::MAX; // nach einmaliger Ausführung abschalten
            } else {
                self.reset();
            }
        }
    }

    pub fn reset(&mut self) {
        self.countdown_autoqnh = self.qnh_time;
    }

    fn calculate_qnh(&self, basic: &NmeaInfo, calculated: &mut DerivedInfo, way_points: &Waypoints) -> bool {
        let next_wp = way_points.lookup_location(&basic.location, 1000.0);

        let airport_elevation = match &next_wp {
            Some(p) => {
                let w = p.0.borrow();
                if w.is_airport() && w.has_elevation { Some(w.elevation) } else { None }
            }
            None => None,
        };

        if let Some(elevation) = airport_elevation {
            Self::calculate_qnh_alt(basic, calculated, elevation);
        } else if calculated.terrain.terrain_valid {
            let alt = calculated.terrain.terrain_altitude;
            Self::calculate_qnh_alt(basic, calculated, alt);
        } else {
            return false;
        }
        true
    }

    fn calculate_qnh_alt(basic: &NmeaInfo, calculated: &mut DerivedInfo, altitude: f64) {
        calculated.pressure = AtmosphericPressure::find_qnh_from_pressure(basic.static_pressure, altitude);
        calculated.pressure_available.update(basic.clock);
    }
}
