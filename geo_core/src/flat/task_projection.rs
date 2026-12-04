// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::{GeoBounds, GeoPoint};
use super::FlatProjection;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TaskProjection {
    pub projection: FlatProjection,
    pub bounds: GeoBounds,
}

impl Default for TaskProjection {
    fn default() -> Self {
        Self {
            projection: FlatProjection::default(),
            bounds: GeoBounds::invalid(),
        }
    }
}

impl TaskProjection {
    pub fn new(bounds: GeoBounds) -> Self {
        let mut result = Self {
            projection: FlatProjection::default(),
            bounds,
        };
        let center = bounds.get_center();
        result.projection.set_center(center);
        result
    }

    pub fn reset(&mut self, reference: GeoPoint) {
        self.projection.set_invalid();
        self.bounds = GeoBounds::from_point(reference);
    }

    pub fn scan(&mut self, reference: GeoPoint) -> bool {
        self.bounds.extend(reference)
    }

    pub fn update(&mut self) -> bool {
        let old_center = self.projection.get_center();
        let new_center = self.bounds.get_center();
        if new_center == old_center {
            return false;
        }
        self.projection.set_center(new_center);
        true
    }

    pub fn get_bounds(&self) -> GeoBounds {
        self.bounds
    }

    pub fn approx_radius(&self) -> f64 {
        let center = self.projection.get_center();
        center.distance_s(&self.bounds.get_south_west())
            .max(center.distance_s(&self.bounds.get_north_east()))
    }
}
