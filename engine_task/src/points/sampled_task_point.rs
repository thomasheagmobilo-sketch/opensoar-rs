// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use std::cell::Cell;

use engine_glide::AircraftState;
use geo_core::flat::FlatProjection;
use geo_core::{GeoPoint, SearchPoint, SearchPointVector};

use crate::observation_zones::Boundary;


#[derive(Clone, Debug)]
pub struct SampledTaskPoint {
    pub(crate) boundary_scored: bool,
    pub(crate) past: Cell<bool>,
    pub(crate) nominal_points: SearchPointVector,
    pub(crate) sampled_points: SearchPointVector,
    pub(crate) boundary_points: SearchPointVector,
    pub(crate) search_max_total: SearchPoint,
    pub(crate) search_max: SearchPoint,
    pub(crate) search_min: SearchPoint,
}

impl SampledTaskPoint {
    pub fn new(location: GeoPoint, is_scored: bool) -> Self {
        let mut search_max = SearchPoint::new(location);
        let mut search_min = search_max;
        search_max.set_invalid();
        search_min.set_invalid();

        Self {
            boundary_scored: is_scored,
            past: Cell::new(false),
            nominal_points: SearchPointVector::from(vec![SearchPoint::new(location)]),
            sampled_points: SearchPointVector::new(),
            boundary_points: SearchPointVector::new(),
            search_max_total: SearchPoint::default(),
            search_max,
            search_min,
        }
    }

    pub fn reset(&mut self) {
        self.sampled_points.clear();
    }

    pub fn get_location(&self) -> GeoPoint {
        self.nominal_points[0].get_location()
    }

    pub fn get_location_max_total(&self) -> GeoPoint {
        self.search_max_total.get_location()
    }

    pub fn get_location_max(&self) -> GeoPoint {
        self.search_max.get_location()
    }

    pub fn get_location_min(&self) -> GeoPoint {
        self.search_min.get_location()
    }

    pub fn interpolate_location_min_max(&self, p: f64) -> GeoPoint {
        self.get_location_min().interpolate(&self.get_location_max(), p)
    }

    pub fn update_oz(&mut self, projection: &FlatProjection, boundary: &Boundary) {
        let front = self.nominal_points[0];
        self.search_max = front;
        self.search_min = front;
        self.boundary_points.clear();

        for point in boundary.iter() {
            self.boundary_points.push(SearchPoint::new(*point));
        }

        self.update_projection(projection);
    }

    pub fn add_inside_sample(
        &mut self,
        state: &AircraftState,
        projection: &FlatProjection,
    ) -> bool {
        if self.sampled_points.is_inside_geo(&state.location) {
            return false;
        }

        self.sampled_points
            .push(SearchPoint::new_projected(state.location, projection));

        let changed = self.sampled_points.prune_interior();
        self.sampled_points.thin_to_size(64) || changed
    }

    pub fn has_sampled(&self) -> bool {
        !self.sampled_points.is_empty()
    }

    pub fn get_sampled_points(&self) -> &SearchPointVector {
        &self.sampled_points
    }

    pub fn get_boundary_points(&self) -> &SearchPointVector {
        &self.boundary_points
    }

    pub fn get_nominal_points(&self) -> &SearchPointVector {
        &self.nominal_points
    }

    pub fn is_boundary_scored(&self) -> bool {
        self.boundary_scored
    }

    pub fn set_past(&self, past: bool) {
        self.past.set(past);
    }

    pub fn clear_sample_all_but_last(
        &mut self,
        state: &AircraftState,
        projection: &FlatProjection,
    ) {
        if self.has_sampled() {
            self.sampled_points.clear();
            self.sampled_points
                .push(SearchPoint::new_projected(state.location, projection));
        }
    }

    pub fn update_projection(&mut self, projection: &FlatProjection) {
        self.search_max.project(projection);
        self.search_min.project(projection);
        self.nominal_points.project(projection);
        self.sampled_points.project(projection);
        self.boundary_points.project(projection);
    }

    pub fn get_search_points(&self) -> &SearchPointVector {

        if self.has_sampled() {
            return &self.sampled_points;
        }

        if self.past.get() {
            return &self.nominal_points;
        }

        &self.boundary_points
    }

    pub fn set_search_max_total(&mut self, location: &SearchPoint) {
        self.search_max_total = *location;
    }

    pub fn set_search_max(&mut self, location: &SearchPoint) {
        self.search_max = *location;
    }

    pub fn set_search_min(&mut self, location: &SearchPoint) {
        self.search_min = *location;
    }
}
