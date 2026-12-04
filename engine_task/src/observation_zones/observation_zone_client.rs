// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use super::{Boundary, ObservationZonePoint};
use crate::points::TaskPoint;
use geo_core::GeoPoint;

pub struct ObservationZoneClient {
    oz_point: Box<dyn ObservationZonePoint>,
}

impl ObservationZoneClient {
    pub fn new(oz: Box<dyn ObservationZonePoint>) -> Self {
        Self { oz_point: oz }
    }

    pub fn get_observation_zone(&self) -> &dyn ObservationZonePoint {
        self.oz_point.as_ref()
    }

    pub fn is_in_sector(&self, location: GeoPoint) -> bool {
        self.oz_point.is_in_sector(location)
    }

    pub fn can_start_through_top(&self) -> bool {
        self.oz_point.can_start_through_top()
    }

    pub fn transition_constraint(&self, location: GeoPoint, last_location: GeoPoint) -> bool {
        self.oz_point.transition_constraint(location, last_location)
    }

    pub fn get_boundary(&self) -> Boundary {
        self.oz_point.get_boundary()
    }

    pub fn score_adjustment(&self) -> f64 {
        self.oz_point.score_adjustment()
    }

    pub fn set_legs(&mut self, previous: Option<&TaskPoint>, next: Option<&TaskPoint>) {
        self.oz_point.set_legs(
            previous.map(|p| p.get_location()),
            next.map(|p| p.get_location()),
        );
    }

}
