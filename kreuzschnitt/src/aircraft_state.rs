// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! NMEA/Aircraft.cpp `ToAircraftState`

use basis_core::time::stamp::TimeStamp;
use computer::state::{DerivedInfo, MoreData};
use engine_glide::AircraftState;
use geo_core::GeoPoint;

/// `ToAircraftState(info, calculated)`
pub fn to_aircraft_state(info: &MoreData, calculated: &DerivedInfo) -> AircraftState {
    let mut a = AircraftState::blank();
    a.ground_speed = info.ground_speed;
    a.true_airspeed = info.true_airspeed;
    a.altitude = if info.nav_altitude_available() { info.nav_altitude } else { 0.0 };
    a.working_band_fraction = calculated.common_stats.height_fraction_working;
    a.altitude_agl =
        if info.nav_altitude_available() && calculated.terrain.terrain_valid { calculated.terrain.altitude_agl } else { 0.0 };
    a.vario = info.brutto_vario;
    a.netto_vario = info.netto_vario;
    a.time = if info.time_available.is_valid() { info.time } else { TimeStamp::undefined() };
    a.location = if info.location_available.is_valid() { info.location } else { GeoPoint::invalid() };
    a.track = info.track;
    a.g_load = if info.acceleration.available { info.acceleration.g_load } else { 1.0 };
    a.wind = calculated.get_wind_or_zero();
    a.flying = calculated.flight.flying;
    a
}
