// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Solvers/Retrospective.{hpp,cpp}
//! `std::list<NearWaypoint>` ist ein `Vec`; der Mutex entfällt (Einzelthread). Die Waypoints
//! (Referenz-Member des Originals) werden jeder Methode übergeben.

use engine_trace_wp::waypoint::{WaypointPtr, Waypoints};
use geo_core::GeoPoint;
use math_core::Angle;

#[derive(Clone)]
pub struct NearWaypoint {
    pub waypoint: WaypointPtr,
    pub location: GeoPoint,
    pub range: f64,
    pub leg_in: f64,
    pub actual_in: f64,
    pub bearing: Angle,
}

impl NearWaypoint {
    /// NearWaypoint(waypoint, location); `bearing` ist im Original uninitialisiert (nie gelesen)
    pub fn new(waypoint: WaypointPtr, location: GeoPoint) -> Self {
        let range = location.distance(&waypoint.0.borrow().location);
        Self { waypoint, location, range, leg_in: 0.0, actual_in: 0.0, bearing: Angle::zero() }
    }

    /// NearWaypoint(waypoint, location, previous)
    pub fn new_with_previous(waypoint: WaypointPtr, location: GeoPoint, previous: &NearWaypoint) -> Self {
        let range = location.distance(&waypoint.0.borrow().location);
        let mut s = Self {
            waypoint,
            location,
            range,
            leg_in: 0.0,
            actual_in: 0.0,
            bearing: Angle::zero(),
        };
        s.update_leg(previous);
        s
    }

    pub fn update_location(&mut self, location_now: &GeoPoint) -> bool {
        let range_now = location_now.distance(&self.waypoint.0.borrow().location);
        if range_now < self.range {
            self.range = range_now;
            self.location = *location_now;
            return true;
        }
        false
    }

    pub fn update_leg(&mut self, previous: &NearWaypoint) {
        self.leg_in = previous
            .waypoint
            .0
            .borrow()
            .location
            .distance(&self.waypoint.0.borrow().location);
        self.actual_in = previous.location.distance(&self.location);
        self.bearing = previous.location.bearing(&self.location);
    }
}

pub struct Retrospective {
    candidate_list: Vec<NearWaypoint>,
    pub search_range: f64,
    pub angle_tolerance: Angle,
}

impl Retrospective {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self { candidate_list: Vec::new(), search_range: 15000.0, angle_tolerance: Angle::degrees(25.0) }
    }

    pub fn get_near_waypoint_list(&self) -> Vec<NearWaypoint> {
        self.candidate_list.clone()
    }

    pub fn clear(&mut self) {
        self.candidate_list.clear();
    }

    pub fn reset(&mut self) {
        self.clear();
    }

    fn prune_candidates(&mut self) {
        assert!(self.candidate_list.len() > 2);
        let mut it_best = 0usize;
        let mut erase = false;
        let mut it1 = 1usize;
        while it1 + 1 < self.candidate_list.len() {
            let it2 = it1 + 1;
            if self.candidate_list[it1]
                .bearing
                .compare_roughly(self.candidate_list[it2].bearing, self.angle_tolerance)
            {
                it_best = it1;
                erase = true;
            }
            it1 += 1;
        }

        if erase {
            self.candidate_list.remove(it_best);
            let previous = self.candidate_list[it_best - 1].clone();
            self.candidate_list[it_best].update_leg(&previous);
        }
    }

    pub fn calc_distances(&self, d_ach: &mut f64, d_can: &mut f64) {
        *d_ach = 0.0;
        *d_can = 0.0;
        for it0 in self.candidate_list.iter().skip(1) {
            *d_ach += it0.actual_in;
            *d_can += it0.leg_in;
        }
    }

    pub fn update_sample(&mut self, waypoints: &Waypoints, aircraft_location: &GeoPoint) -> bool {
        assert!(aircraft_location.is_valid());

        let waypoint = match waypoints.lookup_location(aircraft_location, self.search_range) {
            Some(w) => w,
            None => return false,
        };

        // ignore if none found in actual search range
        if waypoint.0.borrow().location.distance(aircraft_location) > self.search_range {
            return false;
        }

        // initialise with first point found
        if self.candidate_list.is_empty() {
            self.candidate_list.push(NearWaypoint::new(waypoint, *aircraft_location));
            return true;
        }

        let mut changed = false;

        let last_idx = self.candidate_list.len() - 1;
        // update current task point if improved
        changed |= self.candidate_list[last_idx].update_location(aircraft_location);

        let back_id = self.candidate_list[last_idx].waypoint.0.borrow().id;
        let wp_id = waypoint.0.borrow().id;
        if back_id != wp_id {
            // near new waypoint; first check if it's outside range
            let dist_wpwp = waypoint
                .0
                .borrow()
                .location
                .distance(&self.candidate_list[last_idx].location);
            if dist_wpwp <= self.search_range && self.candidate_list.len() > 1 {
                // if we have a previous, we can see if this one is a better replacement
                let previous = self.candidate_list[last_idx - 1].clone();
                let d_prev_back = previous.location.distance(&self.candidate_list[last_idx].location);
                let d_prev_candidate = previous.location.distance(&waypoint.0.borrow().location);
                if d_prev_candidate > d_prev_back {
                    // replace back with new point
                    let wp2 = waypoint.clone();
                    self.candidate_list[last_idx] =
                        NearWaypoint::new_with_previous(wp2, *aircraft_location, &previous);
                    changed = true;
                }
            }

            let back_id_now = self.candidate_list[last_idx].waypoint.0.borrow().id;
            if dist_wpwp > self.search_range && back_id_now != wp_id {
                // far enough away (not overlapping) that can consider this a new point
                let previous = self.candidate_list[last_idx].clone();
                self.candidate_list
                    .push(NearWaypoint::new_with_previous(waypoint, *aircraft_location, &previous));
                changed = true;
            }
        }

        if self.candidate_list.len() < 2 {
            return changed;
        } else if changed && self.candidate_list.len() > 2 {
            self.prune_candidates();
        }

        if changed {
            let mut d_ach = 0.0;
            let mut d_can = 0.0;
            self.calc_distances(&mut d_ach, &mut d_can);
        }

        changed
    }
}

