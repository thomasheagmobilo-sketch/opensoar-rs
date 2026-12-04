// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use std::borrow::Borrow;
use std::cell::Cell;
use crate::{GeoPoint, GeoVector};

#[derive(Debug)]
pub struct GeoVectorMemento {
    origin: Cell<GeoPoint>,
    destination: Cell<GeoPoint>,
    value: Cell<GeoVector>,
}

impl Default for GeoVectorMemento {
    fn default() -> Self {
        Self::new()
    }
}

impl GeoVectorMemento {
    pub const fn new() -> Self {
        Self {
            origin: Cell::new(GeoPoint::zero()),
            destination: Cell::new(GeoPoint::zero()),
            value: Cell::new(GeoVector::invalid()),
        }
    }

    pub fn calc<O, D>(&self, origin: O, destination: D) -> GeoVector
    where
        O: Borrow<GeoPoint>,
        D: Borrow<GeoPoint>,
    {
        let origin_value = *origin.borrow();
        let destination_value = *destination.borrow();

        if !self.value.get().is_valid() ||
            origin_value != self.origin.get() ||
            destination_value != self.destination.get() {
            self.origin.set(origin_value);
            self.destination.set(destination_value);
            self.value.set(GeoVector::from_points(&self.origin.get(), &self.destination.get()));
        }

        self.value.get()
    }
}
