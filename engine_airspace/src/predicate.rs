// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Engine/Airspace/Predicate/*.{hpp,cpp}

use geo_core::AGeoPoint;

use crate::abstract_airspace::AbstractAirspace;

/// std::function<bool(const AbstractAirspace &)>
pub type AirspacePredicate<'a> = &'a dyn Fn(&AbstractAirspace) -> bool;

pub fn airspace_predicate_true(_: &AbstractAirspace) -> bool {
    true
}

/// MakeAndPredicate
pub fn make_and_predicate<A, B>(a: A, b: B) -> impl Fn(&AbstractAirspace) -> bool
where
    A: Fn(&AbstractAirspace) -> bool,
    B: Fn(&AbstractAirspace) -> bool,
{
    move |t| a(t) && b(t)
}

pub struct OutsideAirspacePredicate {
    location: AGeoPoint,
}

impl OutsideAirspacePredicate {
    pub fn new(location: AGeoPoint) -> Self {
        Self { location }
    }

    pub fn call(&self, airspace: &AbstractAirspace) -> bool {
        !airspace.inside_geo(&self.location.point)
    }
}

pub struct AirspacePredicateHeightRange {
    h_min: f64,
    h_max: f64,
}

impl AirspacePredicateHeightRange {
    pub fn new(h_min: f64, h_max: f64) -> Self {
        Self { h_min, h_max }
    }

    pub fn call(&self, t: &AbstractAirspace) -> bool {
        t.get_top().altitude >= self.h_min && t.get_base().altitude <= self.h_max
    }
}

pub struct AirspacePredicateHeightRangeExcludeTwo {
    height_range: AirspacePredicateHeightRange,
    outside1: OutsideAirspacePredicate,
    outside2: OutsideAirspacePredicate,
}

impl AirspacePredicateHeightRangeExcludeTwo {
    pub fn new(h_min: f64, h_max: f64, p1: AGeoPoint, p2: AGeoPoint) -> Self {
        Self {
            height_range: AirspacePredicateHeightRange::new(h_min, h_max),
            outside1: OutsideAirspacePredicate::new(p1),
            outside2: OutsideAirspacePredicate::new(p2),
        }
    }

    pub fn call(&self, t: &AbstractAirspace) -> bool {
        self.height_range.call(t) && self.outside1.call(t) && self.outside2.call(t)
    }
}
