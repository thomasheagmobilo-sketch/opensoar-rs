// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! NMEA/Aircraft.cpp: ToAircraftState.

use engine_glide::AircraftState;
use geo_core::GeoPoint;
use basis_core::TimeStamp;

use crate::state::{DerivedInfo, MoreData};

pub fn to_aircraft_state(info: &MoreData, calculated: &DerivedInfo) -> AircraftState {
    let mut aircraft = AircraftState::blank();

    // SPEED_STATE
    aircraft.ground_speed = info.ground_speed;
    aircraft.true_airspeed = info.true_airspeed;

    // ALTITUDE_STATE
    aircraft.altitude = if info.nav_altitude_available() { info.nav_altitude } else { 0.0 };
    aircraft.working_band_fraction = calculated.common_stats.height_fraction_working;
    aircraft.altitude_agl = if info.nav_altitude_available() && calculated.terrain.terrain_valid {
        calculated.terrain.altitude_agl
    } else {
        0.0
    };

    // VARIO_INFO
    aircraft.vario = info.brutto_vario;
    aircraft.netto_vario = info.netto_vario;

    // AIRCRAFT_STATE
    aircraft.time = if info.time_available.is_valid() { info.time } else { TimeStamp::undefined() };
    aircraft.location = if info.location_available.is_valid() { info.location } else { GeoPoint::invalid() };
    aircraft.track = info.track;
    aircraft.g_load = if info.acceleration.available { info.acceleration.g_load } else { 1.0 };
    aircraft.wind = calculated.get_wind_or_zero();
    aircraft.flying = calculated.flight.flying;
    aircraft
}
