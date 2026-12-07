// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Übersetzung von Engine/Waypoint/Waypoints.{hpp,cpp}

use super::origin::WaypointOrigin;
use super::waypoint::{Waypoint, WaypointPtr, WaypointType};
use crate::util::quad_tree::{Point, QtIter, QuadAccessor, QuadTree};
use crate::util::radix_tree::RadixTree;
use crate::util::serial::Serial;
use crate::util::string_util::normalize_search_string;
use geo_core::flat::{FlatGeoPoint, TaskProjection};
use geo_core::GeoPoint;

const NORMALIZE_BUFFER_SIZE: usize = 4096;

pub struct WaypointAccessor;

impl QuadAccessor<WaypointPtr> for WaypointAccessor {
    fn get_x(wp: &WaypointPtr) -> i32 {
        wp.0.borrow().flat_location.x
    }
    fn get_y(wp: &WaypointPtr) -> i32 {
        wp.0.borrow().flat_location.y
    }
}

pub type WaypointTree = QuadTree<WaypointPtr, WaypointAccessor>;

#[derive(Default)]
pub struct WaypointNameTree {
    tree: RadixTree<WaypointPtr>,
}

impl WaypointNameTree {
    pub fn get<S: AsRef<[u8]> + ?Sized>(&self, name: &S) -> Option<WaypointPtr> {
        if name.as_ref().len() >= NORMALIZE_BUFFER_SIZE {
            return None;
        }
        let n = normalize_search_string(name);
        self.tree.get(&n).cloned()
    }

    pub fn visit_normalised_prefix<V: FnMut(&WaypointPtr)>(&self, prefix: &str, visitor: V) {
        if prefix.len() >= NORMALIZE_BUFFER_SIZE {
            return;
        }
        let n = normalize_search_string(prefix);
        self.tree.visit_prefix(&n, visitor);
    }

    pub fn suggest_normalised_prefix(&self, prefix: &str, max_length: usize) -> Option<Vec<u8>> {
        if prefix.len() >= NORMALIZE_BUFFER_SIZE {
            return None;
        }
        let n = normalize_search_string(prefix);
        self.tree.suggest(&n, max_length)
    }

    pub fn add(&mut self, wp: &WaypointPtr) {
        let (name, shortname) = {
            let w = wp.0.borrow();
            (w.name.clone(), w.shortname.clone())
        };
        self.tree.add(&normalize_search_string(&name), wp);
        if !shortname.is_empty() {
            self.tree.add(&normalize_search_string(&shortname), wp);
        }
    }

    pub fn remove(&mut self, wp: &WaypointPtr) {
        let (name, shortname) = {
            let w = wp.0.borrow();
            (w.name.clone(), w.shortname.clone())
        };
        self.tree.remove(&normalize_search_string(&name), wp);
        if !shortname.is_empty() {
            self.tree.remove(&normalize_search_string(&shortname), wp);
        }
    }

    pub fn clear(&mut self) {
        self.tree.clear();
    }
}

pub struct Waypoints {
    serial: Serial,
    next_id: u32,
    pub waypoint_tree: WaypointTree,
    pub name_tree: WaypointNameTree,
    pub task_projection: TaskProjection,
    home: Option<WaypointPtr>,
}

impl Default for Waypoints {
    fn default() -> Self {
        Self::new()
    }
}

impl Waypoints {
    pub fn new() -> Self {
        Self {
            serial: Serial::new(),
            next_id: 1,
            waypoint_tree: WaypointTree::new(),
            name_tree: WaypointNameTree::default(),
            task_projection: TaskProjection::default(),
            home: None,
        }
    }

    pub fn get_serial(&self) -> &Serial {
        &self.serial
    }

    pub fn optimise(&mut self) {
        if self.waypoint_tree.is_empty() || self.waypoint_tree.have_bounds() {
            return;
        }
        self.task_projection.update();
        let all: Vec<WaypointPtr> = self.waypoint_tree.iter().cloned().collect();
        for w in &all {
            w.0.borrow_mut().project(&self.task_projection.projection);
        }
        self.waypoint_tree.optimise();
    }

    pub fn append(&mut self, wp: WaypointPtr) {
        {
            let mut w = wp.0.borrow_mut();
            if self.waypoint_tree.have_bounds() {
                w.project(&self.task_projection.projection);
                drop(w);
                if !self.waypoint_tree.is_within_bounds(&wp) {
                    self.schedule_optimise();
                }
                w = wp.0.borrow_mut();
            } else if self.is_empty() {
                self.task_projection.reset(w.location);
            }
            w.flags.watched = w.origin == WaypointOrigin::Watched;
            self.task_projection.scan(w.location);
            w.id = self.next_id;
            self.next_id = self.next_id.wrapping_add(1);
        }
        self.waypoint_tree.add(wp.clone());
        self.name_tree.add(&wp);
        self.serial.increment();
    }

    pub fn append_new(&mut self, wp: Waypoint) -> WaypointPtr {
        let ptr = WaypointPtr::new(wp);
        self.append(ptr.clone());
        ptr
    }

    pub fn schedule_optimise(&mut self) {
        self.waypoint_tree.flatten();
        self.waypoint_tree.clear_bounds();
    }

    pub fn clear(&mut self) {
        self.serial.increment();
        self.home = None;
        self.name_tree.clear();
        self.waypoint_tree.clear();
        self.next_id = 1;
    }

    pub fn size(&self) -> u32 {
        self.waypoint_tree.size()
    }

    pub fn is_empty(&self) -> bool {
        self.waypoint_tree.is_empty()
    }

    fn project_query(&self, loc: &GeoPoint, range: f64) -> (Point, u32) {
        let flat_location: FlatGeoPoint = self.task_projection.projection.project_integer(loc);
        let point = Point::new(flat_location.x, flat_location.y);
        let mrange = self.task_projection.projection.project_range_integer(range) as u32;
        (point, mrange)
    }

    pub fn get_nearest(&self, loc: &GeoPoint, range: f64) -> Option<WaypointPtr> {
        if self.is_empty() {
            return None;
        }
        let (point, mrange) = self.project_query(loc, range);
        let found = self.waypoint_tree.find_nearest(&point, mrange);
        if found.0 == self.waypoint_tree.end() {
            return None;
        }
        Some(self.waypoint_tree.get(&found.0).clone())
    }

    pub fn get_nearest_landable(&self, loc: &GeoPoint, range: f64) -> Option<WaypointPtr> {
        self.get_nearest_if(loc, range, |wp: &Waypoint| wp.is_landable())
    }

    pub fn get_nearest_if<P: Fn(&Waypoint) -> bool>(&self, loc: &GeoPoint, range: f64, predicate: P) -> Option<WaypointPtr> {
        if self.is_empty() {
            return None;
        }
        let (point, mrange) = self.project_query(loc, range);
        let found = self.waypoint_tree.find_nearest_if(&point, mrange, |p: &WaypointPtr| predicate(&p.0.borrow()));
        if found.0 == self.waypoint_tree.end() {
            return None;
        }
        Some(self.waypoint_tree.get(&found.0).clone())
    }

    pub fn lookup_name<S: AsRef<[u8]> + ?Sized>(&self, name: &S) -> Option<WaypointPtr> {
        self.name_tree.get(name)
    }

    #[allow(clippy::if_same_then_else)] // bitgleich zu C++: Zweige wie Original
    pub fn lookup_location(&self, loc: &GeoPoint, range: f64) -> Option<WaypointPtr> {
        let wp = self.get_nearest(loc, range)?;
        let (same, close) = {
            let w = wp.0.borrow();
            (w.location == *loc, range > 0. && w.is_close_to(loc, range))
        };
        if same {
            Some(wp)
        } else if close {
            Some(wp)
        } else {
            None
        }
    }

    pub fn get_home(&self) -> Option<WaypointPtr> {
        self.home.clone()
    }

    pub fn find_home(&mut self) -> Option<WaypointPtr> {
        let found = self.waypoint_tree.iter().find(|wp| wp.0.borrow().flags.home).cloned();
        if let Some(wp) = &found {
            self.home = Some(wp.clone());
        }
        found
    }

    pub fn set_home(&mut self, id: u32) -> bool {
        self.home = self.lookup_id(id);
        match &self.home {
            None => false,
            Some(h) => {
                h.0.borrow_mut().flags.home = true;
                true
            }
        }
    }

    pub fn lookup_id(&self, id: u32) -> Option<WaypointPtr> {
        self.waypoint_tree.iter().find(|wp| wp.0.borrow().id == id).cloned()
    }

    pub fn visit_within_range<V: FnMut(&WaypointPtr)>(&self, loc: &GeoPoint, range: f64, visitor: V) {
        if self.is_empty() {
            return;
        }
        let (point, mrange) = self.project_query(loc, range);
        self.waypoint_tree.visit_within_range(&point, mrange, visitor);
    }

    pub fn visit_name_prefix<V: FnMut(&WaypointPtr)>(&self, prefix: &str, visitor: V) {
        self.name_tree.visit_normalised_prefix(prefix, visitor);
    }

    pub fn suggest_name_prefix(&self, prefix: &str, max_length: usize) -> Option<Vec<u8>> {
        self.name_tree.suggest_normalised_prefix(prefix, max_length)
    }

    fn find_leaf_of(&self, wp: &WaypointPtr) -> QtIter {
        let pos = WaypointTree::get_position(wp);
        let target = wp.clone();
        let f = self.waypoint_tree.find_nearest_if(&pos, 0, move |p: &WaypointPtr| *p == target);
        assert!(f.0 != self.waypoint_tree.end());
        f.0
    }

    pub fn erase(&mut self, wp: WaypointPtr) {
        if self.home.as_ref() == Some(&wp) {
            self.home = None;
        }
        let f = self.find_leaf_of(&wp);
        self.name_tree.remove(&wp);
        self.waypoint_tree.erase(&f);
        self.serial.increment();
    }

    pub fn erase_user_markers(&mut self) {
        let mut remove_names: Vec<WaypointPtr> = Vec::new();
        let mut home_cleared = false;
        let home = self.home.clone();
        let mut serial_incs = 0u32;
        self.waypoint_tree.erase_if(|wp: &WaypointPtr| {
            let hit = {
                let w = wp.0.borrow();
                w.origin == WaypointOrigin::User && w.type_ == WaypointType::Marker
            };
            if hit {
                if home.as_ref() == Some(wp) {
                    home_cleared = true;
                }
                remove_names.push(wp.clone());
                serial_incs += 1;
                true
            } else {
                false
            }
        });
        if home_cleared {
            self.home = None;
        }
        for wp in &remove_names {
            self.name_tree.remove(wp);
        }
        for _ in 0..serial_incs {
            self.serial.increment();
        }
    }

    pub fn replace(&mut self, orig: &WaypointPtr, mut replacement: Waypoint) {
        assert!(!self.waypoint_tree.is_empty());
        self.name_tree.remove(orig);
        replacement.id = orig.0.borrow().id;
        if self.waypoint_tree.have_bounds() {
            replacement.project(&self.task_projection.projection);
            let point = Point::new(replacement.flat_location.x, replacement.flat_location.y);
            if !self.waypoint_tree.is_within_bounds_point(&point) {
                self.schedule_optimise();
            }
        }
        let new_ptr = WaypointPtr::new(replacement);
        self.name_tree.add(&new_ptr);
        let f = self.find_leaf_of(orig);
        self.waypoint_tree.replace(&f, new_ptr);
        self.serial.increment();
    }

    pub fn create(location: GeoPoint) -> Waypoint {
        let mut edit_waypoint = Waypoint::new(location);
        edit_waypoint.origin = WaypointOrigin::User;
        edit_waypoint.original_id = 0;
        edit_waypoint
    }

    pub fn check_exists_or_append(&mut self, waypoint: WaypointPtr) -> WaypointPtr {
        let name = waypoint.0.borrow().name.clone();
        if let Some(found) = self.lookup_name(&name) {
            let loc = waypoint.0.borrow().location;
            if found.0.borrow().is_close_to(&loc, 100.) {
                return found;
            }
        }
        self.append(waypoint.clone());
        waypoint
    }

    pub fn generate_takeoff_point(&self, location: GeoPoint, terrain_alt: f64) -> Waypoint {
        let mut to_point = Waypoint::new(location);
        to_point.elevation = terrain_alt;
        to_point.has_elevation = true;
        to_point.name = b"(takeoff)".to_vec();
        to_point.type_ = WaypointType::Outlanding;
        to_point
    }

    pub fn add_takeoff_point(&mut self, location: GeoPoint, terrain_alt: f64) {
        if let Some(old) = self.lookup_name("(takeoff)") {
            self.erase(old);
        }
        if self.get_nearest_landable(&location, 5000.).is_none() {
            let new_waypoint = self.generate_takeoff_point(location, terrain_alt);
            self.append_new(new_waypoint);
        }
        self.optimise();
    }

    /// begin()/end(): Iteration in Original-Reihenfolge
    pub fn iter(&self) -> impl Iterator<Item = &WaypointPtr> {
        self.waypoint_tree.iter()
    }
}
