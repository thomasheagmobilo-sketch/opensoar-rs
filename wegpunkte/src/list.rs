// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Waypoint/WaypointList.{hpp,cpp} und WaypointListBuilder.{hpp,cpp}

use crate::filter::WaypointFilter;
use engine_task::shapes::fai_triangle_point_validator::FAITrianglePointValidator;
use engine_trace_wp::waypoint::{WaypointPtr, Waypoints};
use geo_core::{GeoPoint, GeoVector};
use terrain_core::libcxx_sort::sort_by;

pub struct WaypointListItem {
    pub waypoint: WaypointPtr,
    vec: GeoVector,
}

impl WaypointListItem {
    pub fn new(waypoint: WaypointPtr) -> Self {
        Self { waypoint, vec: GeoVector::invalid() }
    }

    pub fn reset_vector(&mut self) {
        self.vec.set_invalid();
    }

    pub fn get_vector(&mut self, location: &GeoPoint) -> &GeoVector {
        if !self.vec.is_valid() {
            self.vec = GeoVector::from_points(location, &self.waypoint.0.borrow().location);
        }
        &self.vec
    }
}

#[derive(Default)]
pub struct WaypointList {
    pub items: Vec<WaypointListItem>,
}

/// Elemente nach der von `sort_by` bestimmten Index-Reihenfolge umordnen
fn permute(items: &mut Vec<WaypointListItem>, idx: &[u32]) {
    let mut old: Vec<Option<WaypointListItem>> = std::mem::take(items).into_iter().map(Some).collect();
    for &i in idx {
        items.push(old[i as usize].take().unwrap());
    }
}

impl WaypointList {
    pub fn new() -> Self {
        Self::default()
    }

    /// std::sort mit Abstand (libc++-Reihenfolge; der Schlüssel hängt nur vom Element ab)
    pub fn sort_by_distance(&mut self, location: &GeoPoint) {
        let key: Vec<f64> = self.items.iter_mut().map(|i| i.get_vector(location).distance).collect();
        let mut idx: Vec<u32> = (0..self.items.len() as u32).collect();
        sort_by(&mut idx[..], |&a, &b| key[a as usize] < key[b as usize]);
        permute(&mut self.items, &idx);
    }

    pub fn sort_by_name(&mut self) {
        let key: Vec<String> = self.items.iter().map(|i| i.waypoint.0.borrow().name.clone()).collect();
        let mut idx: Vec<u32> = (0..self.items.len() as u32).collect();
        sort_by(&mut idx[..], |&a, &b| key[a as usize].as_bytes() < key[b as usize].as_bytes());
        permute(&mut self.items, &idx);
    }

    /// std::unique mit Zeigergleichheit
    pub fn make_unique(&mut self) {
        let mut out: Vec<WaypointListItem> = Vec::new();
        for it in std::mem::take(&mut self.items) {
            match out.last() {
                Some(last) if last.waypoint == it.waypoint => {}
                _ => out.push(it),
            }
        }
        self.items = out;
    }
}

/// WaypointListBuilder
pub struct WaypointListBuilder<'a, 'b> {
    filter: &'a WaypointFilter,
    location: GeoPoint,
    triangle_validator: FAITrianglePointValidator<'b>,
}

impl<'a, 'b> WaypointListBuilder<'a, 'b> {
    pub fn new(filter: &'a WaypointFilter, location: GeoPoint, triangle_validator: FAITrianglePointValidator<'b>) -> Self {
        Self { filter, location, triangle_validator }
    }

    pub fn visit(&self, waypoints: &Waypoints, list: &mut WaypointList) {
        let mut add = |wp: &WaypointPtr| {
            if self.filter.matches(&wp.0.borrow(), self.location, &self.triangle_validator) {
                list.items.push(WaypointListItem::new(wp.clone()));
            }
        };
        if self.filter.distance > 0.0 {
            waypoints.visit_within_range(&self.location, self.filter.distance, &mut add);
        } else {
            let prefix = String::from_utf8_lossy(&self.filter.name).into_owned();
            waypoints.visit_name_prefix(&prefix, &mut add);
        }
    }
}
