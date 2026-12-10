// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use geo_core::flat::{FlatGeoPoint, FlatProjection};
use geo_core::GeoPoint;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
#[allow(non_camel_case_types)] // Namen 1:1 zu C++-Enum
pub enum WaypointType {
    NORMAL = 0,
    AIRFIELD = 1,
    OUTLANDING = 2,
    MOUNTAIN_TOP = 3,
    MOUNTAIN_PASS = 4,
    BRIDGE = 5,
    TUNNEL = 6,
    TOWER = 7,
    POWERPLANT = 8,
    OBSTACLE = 9,
    THERMAL_HOTSPOT = 10,
    MARKER = 11,
    VOR = 12,
    NDB = 13,
    DAM = 14,
    CASTLE = 15,
    INTERSECTION = 16,
    REPORTING_POINT = 17,
    PGTAKEOFF = 18,
    PGLANDING = 19,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct WaypointFlags {
    pub turn_point: bool,
    pub home: bool,
    pub start_point: bool,
    pub finish_point: bool,
    pub watched: bool,
}

#[derive(Clone, Debug)]
pub struct Waypoint {
    pub location: GeoPoint,
    pub flat_location: std::cell::Cell<FlatGeoPoint>,
    pub elevation: f64,
    pub has_elevation: bool,
    pub shortname: Vec<u8>,
    pub name: Vec<u8>,
    pub comment: Vec<u8>,
    pub details: Vec<u8>,
    pub id: std::cell::Cell<u32>,
    pub original_id: u32,
    pub flags: WaypointFlags,
    pub waypoint_type: WaypointType,
    /// Index von `WaypointOrigin` (nur durchgereicht, damit `Waypoints::Append` das `watched`-Flag wie das Original setzt)
    pub origin: u8,
    /// Funkfrequenz in kHz (0 = nicht definiert), entspricht `RadioFrequency::GetKiloHertz()` des Originals
    pub radio_khz: u32,
}

pub type WaypointPtr = Rc<Waypoint>;

impl Waypoint {
    pub fn new(location: GeoPoint) -> Self {
        Self {
            location,
            flat_location: std::cell::Cell::new(FlatGeoPoint::new(0, 0)),
            elevation: 0.0,
            has_elevation: false,
            shortname: Vec::new(),
            name: Vec::new(),
            comment: Vec::new(),
            details: Vec::new(),
            id: std::cell::Cell::new(0),
            original_id: 0,
            flags: WaypointFlags::default(),
            waypoint_type: WaypointType::NORMAL,
            origin: 0,
            radio_khz: 0,
        }
    }

    pub fn is_landable(&self) -> bool {
        self.waypoint_type == WaypointType::AIRFIELD
            || self.waypoint_type == WaypointType::OUTLANDING
    }

    pub fn is_airport(&self) -> bool {
        self.waypoint_type == WaypointType::AIRFIELD
    }

    pub fn is_turnpoint(&self) -> bool {
        self.flags.turn_point
    }

    pub fn is_startpoint(&self) -> bool {
        self.flags.start_point
    }

    pub fn is_finishpoint(&self) -> bool {
        self.flags.finish_point
    }

    pub fn get_elevation_or_zero(&self) -> f64 {
        if self.has_elevation { self.elevation } else { 0.0 }
    }

    pub fn project(&self, projection: &FlatProjection) {
        self.flat_location.set(projection.project_integer(&self.location));
    }

    pub fn is_close_to(&self, location: GeoPoint, range: f64) -> bool {
        self.location.distance(&location) <= range
    }

    pub fn same_id(&self, other: &Waypoint) -> bool {
        self.id.get() == other.id.get()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// w22: `Waypoints::Append`/`Optimise` des Originals schreiben `id` und `flat_location` per const_cast am
    /// geteilten Wegpunkt. In Rust geht das nur ueber `Cell` im Wegpunkt (kein Schreiben durch `Rc::as_ptr`).
    /// Alle Halter muessen die Aenderung sehen.
    #[test]
    fn geteilter_wegpunkt_zeigt_aenderung_allen_haltern() {
        let a: WaypointPtr = Rc::new(Waypoint::new(GeoPoint::zero()));
        let b = a.clone();
        a.id.set(7);
        a.flat_location.set(FlatGeoPoint::new(3, -4));
        assert_eq!(b.id.get(), 7);
        assert_eq!(b.flat_location.get(), FlatGeoPoint::new(3, -4));
        assert!(a.same_id(&b));
        assert_eq!(Rc::strong_count(&a), 2);
    }
}
