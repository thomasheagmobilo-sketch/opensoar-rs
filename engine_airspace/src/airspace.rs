// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Engine/Airspace/Airspace.{hpp,cpp}, Ptr.hpp

use std::cell::RefCell;
use std::rc::Rc;

use basis_core::AtmosphericPressure;
use engine_glide::AircraftState;
use geo_core::flat::{FlatBoundingBox, FlatProjection};
use geo_core::GeoPoint;

use crate::abstract_airspace::{AbstractAirspace, AirspaceIntersectionVector};
use crate::activity::AirspaceActivity;

/// std::shared_ptr<AbstractAirspace> (ConstAirspacePtr: gleicher Typ, nur lesend benutzt).
pub type AirspacePtr = Rc<RefCell<AbstractAirspace>>;

/// class Airspace: FlatBoundingBox + AirspacePtr
#[derive(Clone)]
pub struct Airspace {
    pub bbox: FlatBoundingBox,
    airspace: AirspacePtr,
}

impl Airspace {
    pub fn new(airspace: AirspacePtr, projection: &FlatProjection) -> Self {
        let bbox = airspace.borrow_mut().get_bounding_box(projection);
        Self { bbox, airspace }
    }

    pub fn is_inside_aircraft(&self, loc: &AircraftState) -> bool {
        self.airspace.borrow().inside_aircraft(loc)
    }

    pub fn is_inside(&self, loc: &GeoPoint) -> bool {
        self.airspace.borrow().inside_geo(loc)
    }

    pub fn intersects(&self, g1: &GeoPoint, end: &GeoPoint, projection: &FlatProjection) -> AirspaceIntersectionVector {
        self.airspace.borrow().intersects(g1, end, projection)
    }

    pub fn get_airspace(&self) -> &AirspacePtr {
        &self.airspace
    }

    pub fn get_airspace_ptr(&self) -> AirspacePtr {
        Rc::clone(&self.airspace)
    }

    pub fn set_ground_level(&self, alt: f64) {
        self.airspace.borrow_mut().set_ground_level(alt);
    }

    pub fn need_ground_level(&self) -> bool {
        self.airspace.borrow().need_ground_level()
    }

    pub fn set_flight_level(&self, press: AtmosphericPressure) {
        self.airspace.borrow_mut().set_flight_level(press);
    }

    pub fn set_activity(&self, mask: AirspaceActivity) {
        self.airspace.borrow_mut().set_activity(mask);
    }

    pub fn clear_clearance(&self) {
        self.airspace.borrow_mut().clear_clearance();
    }
}

/// operator==: gleicher enthaltener Luftraum (Zeigergleichheit)
impl PartialEq for Airspace {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.airspace, &other.airspace)
    }
}
