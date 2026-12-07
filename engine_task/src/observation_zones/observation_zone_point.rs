// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use std::any::Any;
use std::cell::Cell;

use super::ObservationZone;
use geo_core::{GeoPoint, GeoVector};
use math_core::Angle;

thread_local! {
    static RAND_STATE: Cell<u64> = const { Cell::new(1) };
}

/// Setzt den Zustand der Zufallsfolge (Projektfestlegung: Kongruenzfolge wie der rand()-Ersatz der Prüftreiber).
pub fn set_rand_state(seed: u64) {
    RAND_STATE.with(|state| state.set(seed));
}

/// `rand()` des Originals (CylinderZone.cpp, TaskAutoPilot.cpp): eine gemeinsame Folge für alle Aufrufer.
pub fn rand() -> i32 {
    RAND_STATE.with(|state| {
        let next = state
            .get()
            .wrapping_mul(1103515245)
            .wrapping_add(12345)
            & 0x7fff_ffff;
        state.set(next);
        (next >> 16) as i32
    })
}

fn cpp_min(a: f64, b: f64) -> f64 {
    if b < a { b } else { a }
}

fn cpp_max(a: f64, b: f64) -> f64 {
    if a < b { b } else { a }
}

pub(crate) fn base_equals(a: &dyn ObservationZonePoint, b: &dyn ObservationZonePoint) -> bool {
    a.shape() == b.shape() && a.get_reference() == b.get_reference()
}

pub(crate) fn random_point_in_sector<T: ObservationZonePoint + ?Sized>(
    oz: &T,
    radius: f64,
    mag: f64,
) -> GeoPoint {
    let reference = oz.get_reference();
    loop {
        let dir = Angle::degrees((rand() % 360) as f64);
        let dmag = cpp_max(cpp_min(radius, 100.0), radius * mag);
        let dis = (0.1 + (rand() % 90) as f64 / 100.0) * dmag;
        let location = GeoVector::new(dis, dir).end_point(&reference);
        if oz.is_in_sector(location) {
            return location;
        }
    }
}

pub trait ObservationZonePoint: ObservationZone + Any {
    fn set_legs(&mut self, previous: Option<GeoPoint>, next: Option<GeoPoint>);

    fn equals(&self, other: &dyn ObservationZonePoint) -> bool;

    fn get_random_point_in_sector(&self, mag: f64) -> GeoPoint;

    fn clone_with_reference(&self, reference: GeoPoint) -> Box<dyn ObservationZonePoint>;

    fn get_reference(&self) -> GeoPoint;

    fn distance_to(&self, reference: GeoPoint) -> f64 {
        self.get_reference().distance(&reference)
    }

    fn as_any(&self) -> &dyn Any;
}
