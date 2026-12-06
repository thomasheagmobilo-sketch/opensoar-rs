// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Computer/Settings.cpp (PlacesOfInterestSettings) und TeamCode/Settings.hpp, soweit die
//! Wegpunkt-Glue-Funktionen sie berühren.

use engine_trace_wp::waypoint::Waypoint;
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TeamCodeSettings {
    pub team_code_reference_waypoint: i32,
}
