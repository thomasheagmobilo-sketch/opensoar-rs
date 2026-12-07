// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Waypoint/HomeGlue.cpp (WaypointGlue::SetHome, SaveHome, FindHome*).

use crate::factory::TerrainLookup;
use crate::lastused::LastUsedWaypoints;
use crate::map_file::{KEY_HOME_LOCATION, KEY_HOME_WAYPOINT, KEY_TEAMCODE_REF_WAYPOINT};
use crate::settings::{PlacesOfInterestSettings, TeamCodeSettings};
use crate::waypoint_glue::GlueLog;
use engine_trace_wp::waypoint::{WaypointPtr, Waypoints};
use geo_core::GeoPoint;
use profile_core::ProfileMap;

/// RasterTerrain, soweit SetHome es braucht
pub trait HomeTerrain: TerrainLookup {
    fn get_terrain_center(&self) -> GeoPoint;
}

/// DeviceBlackboard::SetStartupLocation
pub trait StartupSink {
    fn set_startup_location(&mut self, location: &GeoPoint, altitude: f64);
}

pub fn find_home_id(waypoints: &mut Waypoints, settings: &mut PlacesOfInterestSettings) -> Option<WaypointPtr> {
    if settings.home_waypoint < 0 {
        return None;
    }
    let Some(wp) = waypoints.lookup_id(settings.home_waypoint as u32) else {
        settings.home_waypoint = -1;
        return None;
    };
    let id;
    {
        let w = wp.0.borrow();
        settings.home_location = w.location;
        settings.home_location_available = true;
        if w.has_elevation {
            settings.home_elevation = w.elevation;
            settings.home_elevation_available = true;
        } else {
            settings.home_elevation_available = false;
        }
        id = w.id;
    }
    waypoints.set_home(id);
    Some(wp)
}

pub fn find_home_location(waypoints: &mut Waypoints, settings: &mut PlacesOfInterestSettings) -> Option<WaypointPtr> {
    if !settings.home_location_available {
        settings.home_elevation_available = false;
        return None;
    }
    let Some(wp) = waypoints.lookup_location(&settings.home_location, 100.0) else {
        settings.home_location_available = false;
        settings.home_elevation_available = false;
        return None;
    };
    let id;
    {
        let w = wp.0.borrow();
        if w.has_elevation {
            settings.home_elevation = w.elevation;
            settings.home_elevation_available = true;
        } else {
            settings.home_elevation_available = false;
        }
        settings.home_waypoint = w.id as i32;
        id = w.id;
    }
    waypoints.set_home(id);
    Some(wp)
}

pub fn find_flagged_home(waypoints: &mut Waypoints, settings: &mut PlacesOfInterestSettings) -> Option<WaypointPtr> {
    let wp = waypoints.find_home()?;
    settings.set_home(&wp.0.borrow());
    Some(wp)
}

#[allow(clippy::too_many_arguments)]
pub fn set_home(
    way_points: &mut Waypoints,
    terrain: Option<&dyn HomeTerrain>,
    poi_settings: &mut PlacesOfInterestSettings,
    team_code_settings: &mut TeamCodeSettings,
    last_used: &mut LastUsedWaypoints,
    device_blackboard: Option<&mut dyn StartupSink>,
    log: &mut dyn GlueLog,
    reset: bool,
) {
    if reset {
        poi_settings.home_waypoint = -1;
    }
    let mut wp = find_home_id(way_points, poi_settings);
    if wp.is_none() {
        wp = find_home_location(way_points, poi_settings);
        if wp.is_none() {
            wp = find_flagged_home(way_points, poi_settings);
        }
    }
    if let Some(w) = &wp {
        last_used.add(w.0.borrow().id);
    }
    if reset
        || way_points.is_empty()
        || way_points.lookup_id(team_code_settings.team_code_reference_waypoint as u32).is_none()
    {
        team_code_settings.team_code_reference_waypoint = poi_settings.home_waypoint;
    }
    if let Some(dev) = device_blackboard {
        if let Some(w) = &wp {
            log.log_string(b"Start at home waypoint");
            let w = w.0.borrow();
            dev.set_startup_location(&w.location, if w.has_elevation { w.elevation } else { 0.0 });
        } else if let Some(t) = terrain {
            let loc = t.get_terrain_center();
            log.log_string(b"Start at terrain center");
            dev.set_startup_location(&loc, t.get_terrain_height(&loc).get_value_or_0() as f64);
        }
    }
}

pub fn save_home(profile: &mut ProfileMap, poi_settings: &PlacesOfInterestSettings, team_code_settings: &TeamCodeSettings) {
    profile.set_int(KEY_HOME_WAYPOINT, poi_settings.home_waypoint);
    if poi_settings.home_location_available {
        profile.set_geo_point(KEY_HOME_LOCATION, &poi_settings.home_location);
    }
    profile.set_int(KEY_TEAMCODE_REF_WAYPOINT, team_code_settings.team_code_reference_waypoint);
}
