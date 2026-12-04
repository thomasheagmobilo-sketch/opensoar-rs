// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use super::origin::WaypointOrigin;
use super::radio_frequency::RadioFrequency;
use super::runway::Runway;
use geo_core::flat::{FlatGeoPoint, FlatProjection};
use geo_core::GeoPoint;
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WaypointType {
    Normal,
    Airfield,
    Outlanding,
    MountainTop,
    MountainPass,
    Bridge,
    Tunnel,
    Tower,
    Powerplant,
    Obstacle,
    ThermalHotspot,
    Marker,
    Vor,
    Ndb,
    Dam,
    Castle,
    Intersection,
    ReportingPoint,
    PgTakeoff,
    PgLanding,
}

impl WaypointType {
    pub fn from_index(i: u8) -> Self {
        use WaypointType::*;
        const ALL: [WaypointType; 20] = [
            Normal, Airfield, Outlanding, MountainTop, MountainPass, Bridge, Tunnel, Tower, Powerplant,
            Obstacle, ThermalHotspot, Marker, Vor, Ndb, Dam, Castle, Intersection, ReportingPoint,
            PgTakeoff, PgLanding,
        ];
        ALL[i as usize]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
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
    pub flat_location: FlatGeoPoint,
    pub elevation: f64,
    pub shortname: String,
    pub name: String,
    pub comment: String,
    pub details: String,
    /// std::forward_list<std::string>
    pub files_embed: Vec<String>,
    /// std::forward_list<std::string> (HAVE_RUN_FILE)
    pub files_external: Vec<String>,
    pub id: u32,
    pub original_id: u32,
    pub runway: Runway,
    pub radio_frequency: RadioFrequency,
    pub flags: WaypointFlags,
    pub type_: WaypointType,
    pub origin: WaypointOrigin,
    pub has_elevation: bool,
    pub flat_location_initialised: bool,
}

impl Waypoint {
    pub fn new(location: GeoPoint) -> Self {
        Self {
            location,
            flat_location: FlatGeoPoint::new(0, 0),
            elevation: 0.0,
            shortname: String::new(),
            name: String::new(),
            comment: String::new(),
            details: String::new(),
            files_embed: Vec::new(),
            files_external: Vec::new(),
            id: 0,
            original_id: 0,
            runway: Runway::null(),
            radio_frequency: RadioFrequency::null(),
            flags: WaypointFlags::default(),
            type_: WaypointType::Normal,
            origin: WaypointOrigin::None,
            has_elevation: false,
            flat_location_initialised: false,
        }
    }

    pub fn is_landable(&self) -> bool {
        self.type_ == WaypointType::Airfield || self.type_ == WaypointType::Outlanding
    }

    pub fn is_airport(&self) -> bool {
        self.type_ == WaypointType::Airfield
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
        if self.has_elevation { self.elevation } else { 0. }
    }

    pub fn project(&mut self, projection: &FlatProjection) {
        self.flat_location = projection.project_integer(&self.location);
        self.flat_location_initialised = true;
    }

    pub fn flat_distance_to(&self, f: &FlatGeoPoint) -> u32 {
        assert!(self.flat_location_initialised);
        self.flat_location.distance(f)
    }

    pub fn is_close_to(&self, location: &GeoPoint, range: f64) -> bool {
        self.location.distance(location) <= range
    }
}

/// operator== des Originals: Vergleich der Kennungen
impl PartialEq for Waypoint {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

/// WaypointPtr (std::shared_ptr<const Waypoint>); Gleichheit = Zeigergleichheit.
#[derive(Clone, Debug)]
pub struct WaypointPtr(pub Rc<RefCell<Waypoint>>);

impl WaypointPtr {
    pub fn new(wp: Waypoint) -> Self {
        WaypointPtr(Rc::new(RefCell::new(wp)))
    }
}

impl PartialEq for WaypointPtr {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}
