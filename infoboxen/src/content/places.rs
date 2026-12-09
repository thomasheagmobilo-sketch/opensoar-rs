// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! InfoBoxes/Content/Places.cpp (ohne atc_infobox_panels, die nur Panel-Verweise sind).
use crate::data::InfoBoxData;
use basis_core::Unit;
use computer::settings::ComputerSettings;
use computer::state::{DerivedInfo, MoreData};
use einheiten::units_fmt::format_distance;
use engine_glide::glide_solvers::glide_state::GlideState;
use engine_glide::glide_solvers::mac_cready::MacCready;
use geo_core::GeoVector;

/// UpdateInfoBoxHomeDistance
pub fn update_home_distance(data: &mut InfoBoxData, basic: &MoreData, calc: &DerivedInfo) {
    let vector_home = &calc.common_stats.vector_home;
    if !vector_home.is_valid() {
        data.set_invalid();
        return;
    }

    data.set_value_from_distance(vector_home.distance);

    if basic.track_available.is_valid() {
        data.set_comment_from_bearing_difference(vector_home.bearing - basic.track);
    } else {
        data.set_comment_invalid();
    }
}

/// UpdateInfoBoxHomeAltitudeDiff
pub fn update_home_altitude_diff(
    data: &mut InfoBoxData,
    basic: &MoreData,
    settings: &ComputerSettings,
    calc: &DerivedInfo,
) {
    if !basic.location_available.is_valid()
        || !basic.nav_altitude_available()
        || !settings.polar.glide_polar_task.is_valid()
        || !calc.common_stats.vector_home.is_valid()
        || !settings.poi.home_location_available
        || !settings.poi.home_elevation_available
    {
        data.set_invalid();
        data.set_comment_invalid();
        return;
    }

    let glide_state = GlideState::new(
        basic.location.distance_bearing(&settings.poi.home_location),
        settings.poi.home_elevation + settings.task.safety_height_arrival,
        basic.nav_altitude,
        calc.get_wind_or_zero(),
    );

    let result = MacCready::solve_static(&settings.task.glide, &settings.polar.glide_polar_task, &glide_state);

    data.set_value_from_arrival(result.pure_glide_altitude_difference);
    data.set_comment_from_distance(calc.common_stats.vector_home.distance);
}

/// UpdateInfoBoxTakeoffDistance
pub fn update_takeoff_distance(data: &mut InfoBoxData, basic: &MoreData, calc: &DerivedInfo) {
    let flight = &calc.flight;
    if !basic.location_available.is_valid() || !flight.flying || !flight.takeoff_location.is_valid() {
        data.set_invalid();
        return;
    }

    let vector = GeoVector::from_points(&basic.location, &flight.takeoff_location);
    data.set_value_from_distance(vector.distance);

    if basic.track_available.is_valid() {
        data.set_comment_from_bearing_difference(vector.bearing - basic.track);
    } else {
        data.set_comment_invalid();
    }
}

/// UpdateInfoBoxATCRadial
pub fn update_atc_radial(data: &mut InfoBoxData, basic: &MoreData, settings: &ComputerSettings) {
    let reference = &settings.poi.atc_reference;
    let declination = settings.poi.magnetic_declination;

    if !basic.location_available.is_valid() || !reference.is_valid() {
        data.set_invalid();
        return;
    }

    let vector = GeoVector::from_points(reference, &basic.location);

    let mag_bearing = vector.bearing - declination;
    data.set_value_angle(mag_bearing, b"");

    data.comment.assign(&format_distance(vector.distance, Unit::NauticalMiles, true, 1));
}
