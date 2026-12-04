// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::flat::{FlatGeoPoint, FlatProjection};
use crate::GeoPoint;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SearchPoint {
    pub location: GeoPoint,
    pub flat_location: FlatGeoPoint,
}

impl SearchPoint {
    pub const fn new(location: GeoPoint) -> Self {
        Self {
            location,
            flat_location: FlatGeoPoint::new(0, 0),
        }
    }

    pub const fn new_with_flat(location: GeoPoint, flat_location: FlatGeoPoint) -> Self {
        Self {
            location,
            flat_location,
        }
    }

    pub fn new_projected(location: GeoPoint, projection: &FlatProjection) -> Self {
        Self {
            location,
            flat_location: projection.project_integer(&location),
        }
    }

    pub fn from_flat(flat_location: FlatGeoPoint, projection: &FlatProjection) -> Self {
        Self {
            location: projection.unproject_integer(flat_location),
            flat_location,
        }
    }

    pub const fn invalid() -> Self {
        Self::new(GeoPoint::invalid())
    }

    pub fn is_valid(&self) -> bool {
        self.location.is_valid()
    }

    pub fn set_invalid(&mut self) {
        self.location.set_invalid();
    }

    pub fn project(&mut self, projection: &FlatProjection) {
        self.flat_location = projection.project_integer(&self.location);
    }

    pub const fn get_location(&self) -> GeoPoint {
        self.location
    }

    pub const fn get_flat_location(&self) -> FlatGeoPoint {
        self.flat_location
    }

    pub fn equals(&self, other: &SearchPoint) -> bool {
        self.location == other.location
    }

    pub fn flat_distance_to(&self, other: &SearchPoint) -> u32 {
        self.flat_location.distance(&other.flat_location)
    }

    pub fn flat_square_distance_to(&self, other: &SearchPoint) -> u32 {
        self.flat_location.distance_squared(&other.flat_location)
    }

    pub fn distance_to(&self, reference: &GeoPoint) -> f64 {
        self.location.distance(reference)
    }
}

impl Default for SearchPoint {
    fn default() -> Self {
        Self::new(GeoPoint::zero())
    }
}
