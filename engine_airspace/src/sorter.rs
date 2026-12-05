// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Engine/Airspace/AirspaceSorter.{hpp,cpp}. std::sort = libc++-Introsort aus rtree_rs::libcxx_algo (Gleichstände!).

use std::cell::Cell;

use geo_core::flat::FlatProjection;
use geo_core::{GeoPoint, GeoVector};
use math_core::Angle;
use rtree_rs::libcxx_algo;

use crate::abstract_airspace::AbstractAirspace;
use crate::airspace::AirspacePtr;
use crate::airspaces::Airspaces;
use crate::class::AirspaceClass;

#[derive(Clone)]
pub struct AirspaceSelectInfo {
    airspace: AirspacePtr,
    vec: Cell<GeoVector>,
}

impl AirspaceSelectInfo {
    pub fn new(airspace: AirspacePtr) -> Self {
        Self { airspace, vec: Cell::new(GeoVector::invalid()) }
    }

    pub fn get_airspace(&self) -> &AirspacePtr {
        &self.airspace
    }

    pub fn reset_vector(&mut self) {
        let mut v = self.vec.get();
        v.set_invalid();
        self.vec.set(v);
    }

    pub fn get_vector(&self, location: &GeoPoint, projection: &FlatProjection) -> GeoVector {
        if !self.vec.get().is_valid() {
            let closest_loc = self.airspace.borrow().closest_point(location, projection);
            self.vec.set(GeoVector::from_points(location, &closest_loc));
        }
        self.vec.get()
    }
}

pub struct AirspaceFilterData<'a> {
    pub cls: AirspaceClass,
    pub name_prefix: Option<&'a str>,
    pub direction: Angle,
    pub distance: f64,
}

impl Default for AirspaceFilterData<'_> {
    fn default() -> Self {
        Self {
            cls: AirspaceClass::AIRSPACECLASSCOUNT,
            name_prefix: None,
            direction: Angle::native(-1.0),
            distance: -1.0,
        }
    }
}

impl AirspaceFilterData<'_> {
    pub fn matches(&self, location: &GeoPoint, projection: &FlatProjection, as_: &AbstractAirspace) -> bool {
        if self.cls != AirspaceClass::AIRSPACECLASSCOUNT && as_.get_class() != self.cls && as_.get_type() != self.cls {
            return false;
        }
        if let Some(p) = self.name_prefix
            && !as_.match_name_prefix(p) {
                return false;
            }
        if !self.direction.is_negative() {
            let closest = as_.closest_point(location, projection);
            let bearing = location.bearing(&closest);
            let direction_error = (bearing - self.direction).as_delta().absolute();
            if direction_error > Angle::degrees(18.0) {
                return false;
            }
        }
        if self.distance >= 0.0 {
            let closest = as_.closest_point(location, projection);
            let d = location.distance(&closest);
            if d > self.distance {
                return false;
            }
        }
        true
    }
}

#[allow(clippy::ptr_arg)] // Signatur 1:1 zu C++ (std::vector&)
fn sort_by_distance(vec: &mut Vec<AirspaceSelectInfo>, location: &GeoPoint, projection: &FlatProjection) {
    libcxx_algo::sort(vec, |a: &AirspaceSelectInfo, b: &AirspaceSelectInfo| {
        a.get_vector(location, projection).distance < b.get_vector(location, projection).distance
    });
}

#[allow(clippy::ptr_arg)] // Signatur 1:1 zu C++ (std::vector&)
fn sort_by_name(vec: &mut Vec<AirspaceSelectInfo>) {
    // StringCollate = strcoll im C-Locale = strcmp (Bytevergleich, vorzeichenlos)
    libcxx_algo::sort(vec, |a: &AirspaceSelectInfo, b: &AirspaceSelectInfo| {
        a.airspace.borrow().get_name().as_bytes() < b.airspace.borrow().get_name().as_bytes()
    });
}

pub fn filter_airspaces(airspaces: &Airspaces, location: &GeoPoint, filter: &AirspaceFilterData) -> Vec<AirspaceSelectInfo> {
    let projection = airspaces.get_projection();
    let mut result: Vec<AirspaceSelectInfo> = Vec::new();

    let range = if filter.distance < 0.0 {
        airspaces.query_all()
    } else {
        airspaces.query_within_range(location, filter.distance)
    };
    for i in range {
        if filter.matches(location, projection, &i.get_airspace().borrow()) {
            result.push(AirspaceSelectInfo::new(i.get_airspace_ptr()));
        }
    }

    if filter.direction.is_negative() && filter.distance < 0.0 {
        sort_by_name(&mut result);
    } else {
        sort_by_distance(&mut result, location, projection);
    }
    result
}
