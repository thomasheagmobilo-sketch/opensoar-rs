// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use std::cell::RefCell;
use std::rc::{Rc, Weak};

use geo_core::memento::{DistanceMemento, GeoVectorMemento};
use geo_core::{GeoPoint, GeoVector};
use math_core::Angle;

use crate::ordered::ActiveState;

pub trait LegPoint {
    fn get_location(&self) -> GeoPoint;
    fn get_location_remaining(&self) -> GeoPoint;
    fn get_location_min(&self) -> GeoPoint;
    fn get_location_max(&self) -> GeoPoint;
    fn get_location_max_total(&self) -> GeoPoint;
    fn get_location_scored(&self) -> GeoPoint;
    fn get_location_travelled(&self) -> GeoPoint;
    fn score_adjustment(&self) -> f64;
    fn has_entered(&self) -> bool;
    fn get_active_state(&self) -> ActiveState;
    fn previous(&self) -> Option<Rc<dyn LegPoint>>;
    fn next(&self) -> Option<Rc<dyn LegPoint>>;
    fn scan_distance_nominal(&self) -> f64;
    fn scan_distance_planned(&self) -> f64;
    fn scan_distance_max_total(&self) -> f64;
    fn scan_distance_max(&self) -> f64;
    fn scan_distance_min(&self) -> f64;
    fn scan_distance_remaining(&self, reference: &GeoPoint) -> f64;
    fn scan_distance_scored(&self, reference: &GeoPoint) -> f64;
    fn scan_distance_travelled(&self, reference: &GeoPoint) -> f64;
}

pub struct TaskLeg {
    /// Schwach: das Ziel besitzt diese Strecke (sonst Rc-Zyklus, C++: Referenz).
    destination: RefCell<Option<Weak<dyn LegPoint>>>,
    vector_travelled: RefCell<GeoVector>,
    vector_remaining: RefCell<GeoVector>,
    vector_planned: RefCell<GeoVector>,
    memo_max_total: DistanceMemento,
    memo_max: DistanceMemento,
    memo_min: DistanceMemento,
    memo_nominal: GeoVectorMemento,
    memo_planned: GeoVectorMemento,
    memo_travelled: GeoVectorMemento,
    memo_remaining: GeoVectorMemento,
}

fn fdim(a: f64, b: f64) -> f64 {
    if a > b { a - b } else if a <= b { 0.0 } else { f64::NAN } // std::fdim
}

impl TaskLeg {

    pub fn new_unbound() -> Self {
        Self {
            destination: RefCell::new(None),
            // Original: `GeoVector vector_*;` ohne Initialisierung (in der Praxis 0), nicht Invalid()
            vector_travelled: RefCell::new(GeoVector::zero()),
            vector_remaining: RefCell::new(GeoVector::zero()),
            vector_planned: RefCell::new(GeoVector::zero()),
            memo_max_total: DistanceMemento::new(),
            memo_max: DistanceMemento::new(),
            memo_min: DistanceMemento::new(),
            memo_nominal: GeoVectorMemento::new(),
            memo_planned: GeoVectorMemento::new(),
            memo_travelled: GeoVectorMemento::new(),
            memo_remaining: GeoVectorMemento::new(),
        }
    }

    pub fn bind(&self, destination: Weak<dyn LegPoint>) {
        *self.destination.borrow_mut() = Some(destination);
    }

    // OpenSoar TaskLeg.hpp: destination ist eine Referenz (nie leer); das Rust-Gegenstueck
    // wird in OrderedTaskPoint sofort nach der Konstruktion gebunden (ordered_task_point.rs bind).
    fn destination(&self) -> Rc<dyn LegPoint> {
        self.destination
            .borrow()
            .as_ref()
            .and_then(Weak::upgrade)
            .expect("TaskLeg ohne Ziel: bind fehlt oder Ziel freigegeben")
    }

    fn origin(&self) -> Option<Rc<dyn LegPoint>> {
        self.destination().previous()
    }

    fn next(&self) -> Option<Rc<dyn LegPoint>> {
        self.destination().next()
    }

    fn get_planned_vector(&self) -> GeoVector {
        match self.origin() {
            Some(origin) => self.memo_planned.calc(
                origin.get_location_remaining(),
                self.destination().get_location_remaining(),
            ),
            None => GeoVector::zero(),
        }
    }

    fn get_remaining_vector(&self, reference: &GeoPoint) -> GeoVector {
        let destination = self.destination();

        match destination.get_active_state() {
            ActiveState::AFTER_ACTIVE => self.get_planned_vector(),
            ActiveState::CURRENT_ACTIVE => {
                if !reference.is_valid() {
                    if destination.has_entered() {
                        GeoVector::zero()
                    } else {
                        self.get_planned_vector()
                    }
                } else {
                    self.memo_remaining
                        .calc(*reference, destination.get_location_remaining())
                }
            }
            ActiveState::BEFORE_ACTIVE => GeoVector::zero(),
        }
    }

    fn get_travelled_vector(&self, reference: &GeoPoint) -> GeoVector {
        let destination = self.destination();
        let origin = self.origin();

        match destination.get_active_state() {
            ActiveState::BEFORE_ACTIVE => match origin {
                Some(origin) => self.memo_travelled.calc(
                    origin.get_location_travelled(),
                    destination.get_location_travelled(),
                ),
                None => GeoVector::zero(),
            },
            ActiveState::CURRENT_ACTIVE => match origin {
                None => GeoVector::new(
                    0.0,
                    if reference.is_valid() {
                        reference.bearing(&destination.get_location_remaining())
                    } else {
                        Angle::zero()
                    },
                ),
                Some(origin) => {
                    if destination.has_entered() {
                        self.memo_travelled.calc(
                            origin.get_location_travelled(),
                            destination.get_location_travelled(),
                        )
                    } else if !reference.is_valid() {
                        GeoVector::zero()
                    } else {
                        self.memo_travelled
                            .calc(origin.get_location_travelled(), *reference)
                    }
                }
            },
            ActiveState::AFTER_ACTIVE => match origin {
                Some(origin) => {
                    if origin.has_entered() {
                        let target = if reference.is_valid() {
                            *reference
                        } else {
                            destination.get_location_travelled()
                        };
                        self.memo_travelled
                            .calc(origin.get_location_travelled(), target)
                    } else {
                        GeoVector::zero()
                    }
                }
                None => GeoVector::zero(),
            },
        }
    }

    fn get_scored_distance(&self, reference: &GeoPoint) -> f64 {
        let origin = match self.origin() {
            Some(origin) => origin,
            None => return 0.0,
        };
        let destination = self.destination();
        let adjustment = origin.score_adjustment() - destination.score_adjustment();

        match destination.get_active_state() {
            ActiveState::BEFORE_ACTIVE => fdim(
                origin.get_location_scored().distance(&destination.get_location_scored()),
                adjustment,
            ),
            ActiveState::CURRENT_ACTIVE => {
                if destination.has_entered() {
                    fdim(
                        origin.get_location_scored().distance(&destination.get_location_scored()),
                        adjustment,
                    )
                } else if reference.is_valid() {
                    fdim(
                        reference.projected_distance(
                            &origin.get_location_scored(),
                            &destination.get_location_scored(),
                        ),
                        origin.score_adjustment(),
                    )
                } else {
                    0.0
                }
            }
            ActiveState::AFTER_ACTIVE => {
                if origin.has_entered() && reference.is_valid() {
                    let distance = self
                        .memo_travelled
                        .calc(origin.get_location_scored(), *reference)
                        .distance;
                    fdim(distance, origin.score_adjustment())
                } else {
                    0.0
                }
            }
        }
    }

    pub fn get_nominal_leg_vector(&self) -> GeoVector {
        match (self.origin(), Some(self.destination())) {
            (Some(origin), Some(destination)) => {
                self.memo_nominal.calc(origin.get_location(), destination.get_location())
            }
            _ => GeoVector::zero(),
        }
    }

    pub fn get_maximum_total_leg_distance(&self) -> f64 {
        match (self.origin(), Some(self.destination())) {
            (Some(origin), Some(destination)) => self
                .memo_max_total
                .distance(origin.get_location_max_total(), destination.get_location_max_total()),
            _ => 0.0,
        }
    }

    pub fn get_maximum_leg_distance(&self) -> f64 {
        match (self.origin(), Some(self.destination())) {
            (Some(origin), Some(destination)) => {
                self.memo_max.distance(origin.get_location_max(), destination.get_location_max())
            }
            _ => 0.0,
        }
    }

    pub fn get_minimum_leg_distance(&self) -> f64 {
        match (self.origin(), Some(self.destination())) {
            (Some(origin), Some(destination)) => {
                self.memo_min.distance(origin.get_location_min(), destination.get_location_min())
            }
            _ => 0.0,
        }
    }

    pub fn get_nominal_leg_distance(&self) -> f64 {
        self.get_nominal_leg_vector().distance
    }

    pub fn get_vector_remaining(&self) -> GeoVector {
        *self.vector_remaining.borrow()
    }

    pub fn get_vector_planned(&self) -> GeoVector {
        *self.vector_planned.borrow()
    }

    pub fn get_vector_travelled(&self) -> GeoVector {
        *self.vector_travelled.borrow()
    }

    pub fn scan_distance_nominal(&self) -> f64 {
        self.get_nominal_leg_distance()
            + self.next().map_or(0.0, |next| next.scan_distance_nominal())
    }

    pub fn scan_distance_planned(&self) -> f64 {
        let vector = self.get_planned_vector();
        *self.vector_planned.borrow_mut() = vector;
        vector.distance + self.next().map_or(0.0, |next| next.scan_distance_planned())
    }

    pub fn scan_distance_max_total(&self) -> f64 {
        self.get_maximum_total_leg_distance()
            + self.next().map_or(0.0, |next| next.scan_distance_max_total())
    }

    pub fn scan_distance_max(&self) -> f64 {
        self.get_maximum_leg_distance()
            + self.next().map_or(0.0, |next| next.scan_distance_max())
    }

    pub fn scan_distance_min(&self) -> f64 {
        self.get_minimum_leg_distance()
            + self.next().map_or(0.0, |next| next.scan_distance_min())
    }

    pub fn scan_distance_remaining(&self, reference: &GeoPoint) -> f64 {
        let vector = self.get_remaining_vector(reference);
        *self.vector_remaining.borrow_mut() = vector;
        vector.distance
            + self
                .next()
                .map_or(0.0, |next| next.scan_distance_remaining(reference))
    }

    pub fn scan_distance_scored(&self, reference: &GeoPoint) -> f64 {
        self.get_scored_distance(reference)
            + self
                .next()
                .map_or(0.0, |next| next.scan_distance_scored(reference))
    }

    pub fn scan_distance_travelled(&self, reference: &GeoPoint) -> f64 {
        let vector = self.get_travelled_vector(reference);
        *self.vector_travelled.borrow_mut() = vector;
        vector.distance
            + self
                .next()
                .map_or(0.0, |next| next.scan_distance_travelled(reference))
    }
}
