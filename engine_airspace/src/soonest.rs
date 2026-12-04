// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Engine/Airspace/SoonestAirspace.{hpp,cpp}

use engine_glide::{AircraftState, FloatDuration};
use geo_core::flat::FlatProjection;

use crate::aircraft_performance::AirspaceAircraftPerformance;
use crate::airspace::AirspacePtr;
use crate::airspaces::Airspaces;
use crate::minimum::find_minimum;
use crate::predicate::AirspacePredicate;

#[derive(Clone)]
struct SoonestAirspace {
    airspace: Option<AirspacePtr>,
    time: FloatDuration,
}

impl Default for SoonestAirspace {
    fn default() -> Self {
        Self { airspace: None, time: -1.0 }
    }
}

impl SoonestAirspace {
    fn is_defined(&self) -> bool {
        self.airspace.is_some()
    }
}

fn calculate_soonest_airspace(
    state: &AircraftState,
    perf: &AirspaceAircraftPerformance,
    max_time: FloatDuration,
    projection: &FlatProjection,
    airspace: AirspacePtr,
) -> SoonestAirspace {
    let (closest, solution) = {
        let a = airspace.borrow();
        let closest = a.closest_point(&state.location, projection);
        let solution = a.intercept(state, perf, &closest, &closest);
        (closest, solution)
    };
    let _ = closest;
    if !solution.is_valid() || solution.elapsed_time > max_time {
        return SoonestAirspace::default();
    }
    SoonestAirspace { airspace: Some(airspace), time: solution.elapsed_time }
}

fn compare_soonest_airspace(a: &SoonestAirspace, b: &SoonestAirspace) -> bool {
    a.is_defined() && (!b.is_defined() || a.time < b.time)
}

pub fn find_soonest_airspace(
    airspaces: &Airspaces,
    state: &AircraftState,
    perf: &AirspaceAircraftPerformance,
    predicate: AirspacePredicate,
    max_time: FloatDuration,
) -> Option<AirspacePtr> {
    let projection = airspaces.get_projection();
    let range = perf.get_max_speed() * max_time;
    find_minimum(
        airspaces,
        &state.location,
        range,
        predicate,
        |airspace| calculate_soonest_airspace(state, perf, max_time, projection, airspace),
        compare_soonest_airspace,
    )
    .airspace
}
