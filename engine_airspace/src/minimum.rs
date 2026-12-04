// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Engine/Airspace/Minimum.hpp: FindMinimum (Template). `R::default()` entspricht `Result minimum;`.

use geo_core::GeoPoint;

use crate::abstract_airspace::AbstractAirspace;
use crate::airspace::AirspacePtr;
use crate::airspaces::Airspaces;

pub fn find_minimum<R, P, F, C>(
    airspaces: &Airspaces,
    location: &GeoPoint,
    range: f64,
    predicate: P,
    mut func: F,
    cmp: C,
) -> R
where
    R: Default + Clone,
    P: Fn(&AbstractAirspace) -> bool,
    F: FnMut(AirspacePtr) -> R,
    C: Fn(&R, &R) -> bool,
{
    let mut minimum = R::default();
    for i in airspaces.query_within_range(location, range) {
        let aa = i.get_airspace_ptr();
        if !predicate(&aa.borrow()) {
            continue;
        }
        let result = func(aa);
        if cmp(&result, &minimum) {
            minimum = result;
        }
    }
    minimum
}
