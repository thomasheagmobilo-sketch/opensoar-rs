// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use std::borrow::Borrow;
use std::cell::Cell;
use crate::GeoPoint;

#[derive(Debug)]
pub struct DistanceMemento {
    origin: Cell<GeoPoint>,
    destination: Cell<GeoPoint>,
    value: Cell<f64>,
}

impl Default for DistanceMemento {
    fn default() -> Self {
        Self::new()
    }
}

impl DistanceMemento {
    pub const fn new() -> Self {
        Self {
            origin: Cell::new(GeoPoint::zero()),
            destination: Cell::new(GeoPoint::zero()),
            value: Cell::new(-1.0),
        }
    }

    pub fn distance<O, D>(&self, origin: O, destination: D) -> f64
    where
        O: Borrow<GeoPoint>,
        D: Borrow<GeoPoint>,
    {
        let origin_value = *origin.borrow();
        let destination_value = *destination.borrow();

        if self.value.get() < 0.0 ||
            origin_value != self.origin.get() ||
            destination_value != self.destination.get() {
            self.origin.set(origin_value);
            self.destination.set(destination_value);
            self.value.set(self.origin.get().distance(&self.destination.get()));
        }

        self.value.get()
    }
}
