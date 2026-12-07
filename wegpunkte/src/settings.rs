// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Computer/Settings.cpp (PlacesOfInterestSettings) und TeamCode/Settings.hpp, soweit die
//! Wegpunkt-Glue-Funktionen sie berühren.

use engine_trace_wp::waypoint::Waypoint;
use basis_core::team_code::TeamCode;
use geo_core::GeoPoint;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlacesOfInterestSettings {
    pub home_waypoint: i32,
    pub home_location_available: bool,
    pub home_location: GeoPoint,
    pub home_elevation_available: bool,
    pub home_elevation: f64,
}

impl PlacesOfInterestSettings {
    pub fn clear_home(&mut self) {
        self.home_waypoint = -1;
        self.home_location_available = false;
        self.home_elevation_available = false;
    }

    /// SetHome(const Waypoint &)
    pub fn set_home(&mut self, wp: &Waypoint) {
        self.home_waypoint = wp.id as i32;
        self.home_location = wp.location;
        self.home_location_available = true;
        if wp.has_elevation {
            self.home_elevation = wp.elevation;
            self.home_elevation_available = true;
        } else {
            self.home_elevation_available = false;
        }
    }
}

/// StaticString<4> (team_flarm_callsign): höchstens 3 Zeichen plus NUL.
const CALLSIGN_CAPACITY: usize = 4;

/// TeamCode/Settings.hpp. `team_flarm_id` ist der Rohwert der FlarmId (0 = undefiniert, wie
/// flarm::id::UNDEFINED); das Crate flarm hängt von wegpunkte ab, nicht umgekehrt.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct TeamCodeSettings {
    pub team_code_reference_waypoint: i32,
    pub team_flarm_callsign: [u8; CALLSIGN_CAPACITY],
    pub team_code: TeamCode,
    pub team_flarm_id: u32,
}

impl TeamCodeSettings {
    /// Nur der Wegpunkt-Bezug (für die Wegpunkt-Glue-Funktionen); Rest wie null-initialisiert.
    pub fn with_reference_waypoint(team_code_reference_waypoint: i32) -> Self {
        Self { team_code_reference_waypoint, ..Self::default() }
    }

    /// SetDefaults()
    pub fn set_defaults(&mut self) {
        self.team_code_reference_waypoint = -1;
        self.team_flarm_callsign[0] = 0;
        self.team_flarm_id = 0;
    }

    /// TrackFlarm(FlarmId id, const char *name): `name` None entspricht nullptr.
    pub fn track_flarm(&mut self, id: u32, name: Option<&[u8]>) {
        // Verfolgung starten
        self.team_flarm_id = id;
        self.team_code.clear();
        match name {
            // die ersten Zeichen des Namens übernehmen (StaticString-Zuweisung: abgeschnitten, Rest bleibt)
            Some(n) => {
                let len = n.iter().position(|&b| b == 0).unwrap_or(n.len()).min(CALLSIGN_CAPACITY - 1);
                self.team_flarm_callsign[..len].copy_from_slice(&n[..len]);
                self.team_flarm_callsign[len] = 0;
            }
            None => self.team_flarm_callsign[0] = 0,
        }
    }
}
