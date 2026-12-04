// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use geo_core::{GeoPoint, GeoVector, SpeedVector};

use crate::AircraftState;

use crate::glide_solvers::glide_polar::GlidePolar;
use crate::glide_solvers::glide_result::GlideResult;
use crate::glide_solvers::glide_settings::GlideSettings;
use crate::glide_solvers::glide_state::GlideState;
use crate::glide_solvers::glue_glide_state::TaskPointLike;
use crate::glide_solvers::mac_cready::MacCready;

pub trait OrderedTaskPointLike: TaskPointLike {
    fn vector_planned(&self) -> GeoVector;
    fn vector_travelled(&self) -> GeoVector;
}

pub fn glide_solution_remaining_point<T: TaskPointLike>(
    taskpoint: &T,
    state: &AircraftState,
    settings: &GlideSettings,
    polar: &GlidePolar,
    min_h: f64,
) -> GlideResult {
    let gs = GlideState::remaining(taskpoint, state, min_h);
    MacCready::solve_static(settings, polar, &gs)
}

pub fn glide_solution_remaining_geo(
    location: GeoPoint,
    target: GeoPoint,
    target_elevation: f64,
    altitude: f64,
    wind: SpeedVector,
    settings: &GlideSettings,
    polar: &GlidePolar,
) -> GlideResult {

    let gs = GlideState::new(
        location.distance_bearing(&target),
        target_elevation,
        altitude,
        wind,
    );
    MacCready::solve_static(settings, polar, &gs)
}

pub fn glide_solution_sink<T: TaskPointLike>(
    taskpoint: &T,
    state: &AircraftState,
    settings: &GlideSettings,
    polar: &GlidePolar,
    s: f64,
) -> GlideResult {

    let gs = GlideState::new(
        taskpoint.vector_remaining(state.location),
        taskpoint.elevation(),
        state.altitude,
        state.wind,
    );
    MacCready::solve_sink_static(settings, polar, &gs, s)
}

pub fn glide_solution_planned<T: OrderedTaskPointLike>(
    taskpoint: &T,
    state: &AircraftState,
    settings: &GlideSettings,
    polar: &GlidePolar,
    min_h: f64,
) -> GlideResult {

    let elevation = taskpoint.elevation();
    let min_arrival_altitude = if min_h < elevation { elevation } else { min_h };
    let gs = GlideState::new(
        taskpoint.vector_planned(),
        min_arrival_altitude,
        state.altitude,
        state.wind,
    );
    MacCready::solve_static(settings, polar, &gs)
}

pub fn glide_solution_travelled<T: OrderedTaskPointLike>(
    taskpoint: &T,
    state: &AircraftState,
    settings: &GlideSettings,
    polar: &GlidePolar,
    min_h: f64,
) -> GlideResult {

    let elevation = taskpoint.elevation();
    let min_arrival_altitude = if min_h < elevation { elevation } else { min_h };
    let gs = GlideState::new(
        taskpoint.vector_travelled(),
        min_arrival_altitude,
        state.altitude,
        state.wind,
    );
    MacCready::solve_static(settings, polar, &gs)
}
