// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Brücke `Waypoints` -> `engine_task::waypoint_source::WaypointSource`.
//! `engine_task` kennt `Waypoints` nicht (Kistenzyklus); die Aufgaben fragen die
//! Wegpunktmenge ueber dieses Merkmal. Die Brücke wandelt zwischen dem
//! Wegpunkttyp dieser Kiste und dem schlanken Typ in `engine_task` und merkt sich
//! die Zuordnung, damit ein Wegpunkt immer derselbe `Rc` bleibt.

use super::origin::WaypointOrigin;
use super::waypoint::{Waypoint, WaypointPtr, WaypointType};
use super::waypoints::Waypoints;
use engine_task::waypoint as tw;
use engine_task::waypoint_source::WaypointSource;
use geo_core::GeoPoint;
use std::cell::RefCell;
use std::rc::Rc;

fn type_to_task(t: WaypointType) -> tw::WaypointType {
    use tw::WaypointType as T;
    match t {
        WaypointType::Normal => T::NORMAL,
        WaypointType::Airfield => T::AIRFIELD,
        WaypointType::Outlanding => T::OUTLANDING,
        WaypointType::MountainTop => T::MOUNTAIN_TOP,
        WaypointType::MountainPass => T::MOUNTAIN_PASS,
        WaypointType::Bridge => T::BRIDGE,
        WaypointType::Tunnel => T::TUNNEL,
        WaypointType::Tower => T::TOWER,
        WaypointType::Powerplant => T::POWERPLANT,
        WaypointType::Obstacle => T::OBSTACLE,
        WaypointType::ThermalHotspot => T::THERMAL_HOTSPOT,
        WaypointType::Marker => T::MARKER,
        WaypointType::Vor => T::VOR,
        WaypointType::Ndb => T::NDB,
        WaypointType::Dam => T::DAM,
        WaypointType::Castle => T::CASTLE,
        WaypointType::Intersection => T::INTERSECTION,
        WaypointType::ReportingPoint => T::REPORTING_POINT,
        WaypointType::PgTakeoff => T::PGTAKEOFF,
        WaypointType::PgLanding => T::PGLANDING,
    }
}

fn type_from_task(t: tw::WaypointType) -> WaypointType {
    WaypointType::from_index(t as u8)
}

fn origin_from_task(o: u8) -> WaypointOrigin {
    match o {
        0 => WaypointOrigin::None,
        1 => WaypointOrigin::User,
        2 => WaypointOrigin::Primary,
        3 => WaypointOrigin::Additional,
        4 => WaypointOrigin::Watched,
        _ => WaypointOrigin::Map,
    }
}

fn to_task(w: &Waypoint) -> tw::Waypoint {
    let mut r = tw::Waypoint::new(w.location);
    r.flat_location = std::cell::Cell::new(w.flat_location);
    r.elevation = w.elevation;
    r.has_elevation = w.has_elevation;
    r.shortname = w.shortname.clone();
    r.name = w.name.clone();
    r.comment = w.comment.clone();
    r.details = w.details.clone();
    r.id = std::cell::Cell::new(w.id);
    r.original_id = w.original_id;
    r.flags = tw::WaypointFlags {
        turn_point: w.flags.turn_point,
        home: w.flags.home,
        start_point: w.flags.start_point,
        finish_point: w.flags.finish_point,
        watched: w.flags.watched,
    };
    r.waypoint_type = type_to_task(w.type_);
    r.origin = w.origin as u8;
    r
}

fn from_task(w: &tw::Waypoint) -> Waypoint {
    let mut r = Waypoint::new(w.location);
    r.flat_location = w.flat_location.get();
    r.elevation = w.elevation;
    r.has_elevation = w.has_elevation;
    r.shortname = w.shortname.clone();
    r.name = w.name.clone();
    r.comment = w.comment.clone();
    r.details = w.details.clone();
    r.id = w.id.get();
    r.original_id = w.original_id;
    r.flags.turn_point = w.flags.turn_point;
    r.flags.home = w.flags.home;
    r.flags.start_point = w.flags.start_point;
    r.flags.finish_point = w.flags.finish_point;
    r.flags.watched = w.flags.watched;
    r.type_ = type_from_task(w.waypoint_type);
    r.origin = origin_from_task(w.origin);
    r
}

pub struct WaypointsAdapter {
    wps: RefCell<Waypoints>,
    /// Zuordnung (Zeiger dieser Kiste, Zeiger der Aufgabenkiste)
    cache: RefCell<Vec<(WaypointPtr, tw::WaypointPtr)>>,
}

impl WaypointsAdapter {
    pub fn new(wps: Waypoints) -> Self {
        Self { wps: RefCell::new(wps), cache: RefCell::new(Vec::new()) }
    }

    /// Gibt die Wegpunktmenge zurueck (Adapter wird verbraucht).
    pub fn into_waypoints(self) -> Waypoints {
        self.wps.into_inner()
    }

    pub fn waypoints(&self) -> std::cell::Ref<'_, Waypoints> {
        self.wps.borrow()
    }

    /// Waypoint dieser Kiste als Wegpunkt der Aufgabenkiste (stets derselbe `Rc`).
    pub fn to_task_ptr(&self, p: &WaypointPtr) -> tw::WaypointPtr {
        self.convert(p)
    }

    fn convert(&self, p: &WaypointPtr) -> tw::WaypointPtr {
        let mut c = self.cache.borrow_mut();
        if let Some((_, t)) = c.iter().find(|(k, _)| Rc::ptr_eq(&k.0, &p.0)) {
            return t.clone();
        }
        let t = Rc::new(to_task(&p.0.borrow()));
        c.push((p.clone(), t.clone()));
        t
    }
}

impl WaypointSource for WaypointsAdapter {
    fn get_nearest_landable(&self, loc: &GeoPoint, range: f64) -> Option<tw::WaypointPtr> {
        let r = self.wps.borrow().get_nearest_landable(loc, range);
        r.map(|p| self.convert(&p))
    }

    fn visit_within_range(&self, loc: &GeoPoint, range: f64, visitor: &mut dyn FnMut(&tw::WaypointPtr)) {
        let mut found: Vec<WaypointPtr> = Vec::new();
        self.wps.borrow().visit_within_range(loc, range, |p| found.push(p.clone()));
        for p in &found {
            let t = self.convert(p);
            visitor(&t);
        }
    }

    fn get_home(&self) -> Option<tw::WaypointPtr> {
        let r = self.wps.borrow().get_home();
        r.map(|p| self.convert(&p))
    }

    fn generate_takeoff_point(&self, loc: &GeoPoint, terrain_alt: f64) -> tw::Waypoint {
        to_task(&self.wps.borrow().generate_takeoff_point(*loc, terrain_alt))
    }

    fn check_exists_or_append(&self, wp: tw::WaypointPtr) -> tw::WaypointPtr {
        let np = WaypointPtr::new(from_task(&wp));
        let res = self.wps.borrow_mut().check_exists_or_append(np.clone());
        if Rc::ptr_eq(&res.0, &np.0) {
            // angehaengt: das Original gibt den eingefuegten Wegpunkt zurueck, dessen `id`
            // erst beim Anhaengen vergeben wurde -> Wegpunkt der Aufgabenkiste neu aus `np` bilden
            let t = Rc::new(to_task(&np.0.borrow()));
            self.cache.borrow_mut().push((np, t.clone()));
            t
        } else {
            self.convert(&res)
        }
    }
}
