// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Engine/Airspace/Airspaces.{hpp,cpp}. Der Baum ist rtree_rs (Boost rstar<16>); Item.id = Index in `items`.
// Reihenfolge der Abfrageergebnisse = Tiefensuche des Baums (wie qbegin/qend in Boost).
// Nicht übersetzt: SetGroundLevels(RasterTerrain) (AirspacesTerrain.cpp).

use std::cell::Cell;
use std::collections::VecDeque;

use basis_core::AtmosphericPressure;
use engine_glide::AircraftState;
use geo_core::flat::{FlatBoundingBox, FlatProjection, TaskProjection};
use geo_core::GeoPoint;
use rtree_rs::{FlatBox, Item, RTree};

use crate::abstract_airspace::AirspaceIntersectionVector;
use crate::activity::AirspaceActivity;
use crate::airspace::{Airspace, AirspacePtr};
use crate::serial::Serial;
use crate::visitor::AirspaceIntersectionVisitor;

pub fn to_flat_box(b: &FlatBoundingBox) -> FlatBox {
    FlatBox::new(b.lower_left.x, b.lower_left.y, b.upper_right.x, b.upper_right.y)
}

pub struct Airspaces {
    // Cell: WarningComputer ruft SetFlightLevels/SetActivity, waehrend der AirspaceWarningManager die Airspaces haelt (C++: Referenz auf dasselbe Objekt)
    qnh: Cell<AtmosphericPressure>,
    activity_mask: Cell<AirspaceActivity>,
    tree: RTree,
    items: Vec<Airspace>,
    task_projection: TaskProjection,
    tmp_as: VecDeque<AirspacePtr>,
    serial: Serial,
}

impl Airspaces {
    #[allow(clippy::new_without_default)] // API 1:1 zu C++-Konstruktor
    pub fn new() -> Self {
        Self {
            qnh: Cell::new(AtmosphericPressure::zero()),
            activity_mask: Cell::new(AirspaceActivity::new()),
            tree: RTree::new(),
            items: Vec::new(),
            task_projection: TaskProjection::default(),
            tmp_as: VecDeque::new(),
            serial: Serial::default(),
        }
    }

    pub fn get_serial(&self) -> &Serial {
        &self.serial
    }

    fn insert(&mut self, as_: Airspace) {
        let id = self.items.len() as i32;
        let bx = to_flat_box(&as_.bbox);
        self.items.push(as_);
        self.tree.insert(Item { id, bx });
    }

    fn resolve(&self, v: Vec<Item>) -> Vec<Airspace> {
        v.into_iter().map(|i| self.items[i.id as usize].clone()).collect()
    }

    pub fn add(&mut self, airspace: AirspacePtr) {
        self.qnh.set(AtmosphericPressure::zero());
        let mut m = self.activity_mask.get();
        m.set_all();
        self.activity_mask.set(m);
        let loc = airspace.borrow().get_reference_location();
        if self.is_empty() {
            self.task_projection.reset(loc);
        }
        self.task_projection.scan(loc);
        self.tmp_as.push_back(airspace);
    }

    pub fn optimise(&mut self) {
        if self.is_empty() {
            return;
        }
        if self.task_projection.update() {
            for i in self.query_all() {
                self.tmp_as.push_back(i.get_airspace_ptr());
            }
            self.tree.clear();
            self.items.clear();
        }
        let tmp: Vec<AirspacePtr> = self.tmp_as.drain(..).collect();
        for i in tmp {
            let as_ = Airspace::new(i, &self.task_projection.projection);
            self.insert(as_);
        }
        self.serial.increment();
    }

    pub fn clear(&mut self) {
        self.tmp_as.clear();
        self.tree.clear();
        self.items.clear();
    }

    pub fn get_size(&self) -> u32 {
        self.tree.size() as u32
    }

    pub fn is_empty(&self) -> bool {
        self.tree.is_empty() && self.tmp_as.is_empty()
    }

    pub fn set_flight_levels(&self, press: AtmosphericPressure) {
        if press.get_hecto_pascal() as i32 != self.qnh.get().get_hecto_pascal() as i32 {
            self.qnh.set(press);
            for v in self.query_all() {
                v.set_flight_level(press);
            }
        }
    }

    pub fn set_activity(&self, mask: AirspaceActivity) {
        if !mask.equals(self.activity_mask.get()) {
            self.activity_mask.set(mask);
            for v in self.query_all() {
                v.set_activity(mask);
            }
        }
    }

    /// QueryAll: bgi::satisfies(true), alle Werte in Baumreihenfolge. Reihenfolge zählt (Sorter, Optimise).
    pub fn query_all(&self) -> Vec<Airspace> {
        let v = self.tree.query(|_| true, |_| true);
        self.resolve(v)
    }

    pub fn query_within_range(&self, location: &GeoPoint, range: f64) -> Vec<Airspace> {
        if self.is_empty() {
            return Vec::new();
        }
        let bx = self.task_projection.projection.project_square(*location, range);
        let v = self.tree.query_intersects_box(&to_flat_box(&bx));
        self.resolve(v)
    }

    pub fn query_intersecting(&self, a: &GeoPoint, b: &GeoPoint) -> Vec<Airspace> {
        if self.is_empty() {
            return Vec::new();
        }
        let pa = self.task_projection.projection.project_integer(a);
        let pb = self.task_projection.projection.project_integer(b);
        let v = self.tree.query_intersects_segment([pa.x, pa.y], [pb.x, pb.y]);
        self.resolve(v)
    }

    #[allow(clippy::reserve_after_initialization)] // Ablauf wie C++
    pub fn visit_intersecting(
        &self,
        loc: &GeoPoint,
        end: &GeoPoint,
        include_inside: bool,
        visitor: &mut dyn AirspaceIntersectionVisitor,
    ) {
        for i in self.query_intersecting(loc, end) {
            if visitor.set_intersections(i.intersects(loc, end, &self.task_projection.projection)) {
                visitor.visit(i.get_airspace_ptr());
            }
        }
        if include_inside {
            for i in self.query_inside(loc) {
                if i.is_inside(end) {
                    let mut v = AirspaceIntersectionVector::new();
                    v.reserve(1);
                    v.push((*loc, *end));
                    visitor.set_intersections(v);
                    visitor.visit(i.get_airspace_ptr());
                }
            }
        }
    }

    /// intersects(Box) && satisfies(IsInside): die Werteprüfung hat keine Nebenwirkung, daher gleiche Treffer
    /// und Reihenfolge wie die Nachfilterung der Box-Abfrage.
    pub fn query_inside(&self, loc: &GeoPoint) -> Vec<Airspace> {
        if self.is_empty() {
            return Vec::new();
        }
        let fl = self.task_projection.projection.project_integer(loc);
        let bx = FlatBox::new(fl.x, fl.y, fl.x, fl.y);
        let v = self.tree.query_intersects_box(&bx);
        self.resolve(v).into_iter().filter(|as_| as_.is_inside(loc)).collect()
    }

    pub fn query_inside_aircraft(&self, aircraft: &AircraftState) -> Vec<Airspace> {
        if self.is_empty() {
            return Vec::new();
        }
        let fl = self.task_projection.projection.project_integer(&aircraft.location);
        let bx = FlatBox::new(fl.x, fl.y, fl.x, fl.y);
        let v = self.tree.query_intersects_box(&bx);
        self.resolve(v).into_iter().filter(|as_| as_.is_inside_aircraft(aircraft)).collect()
    }

    pub fn get_projection(&self) -> &FlatProjection {
        &self.task_projection.projection
    }

    pub fn clear_clearances(&mut self) {
        for v in self.query_all() {
            v.clear_clearance();
        }
    }

    /// SynchroniseInRange (is_permutation über Zeigergleichheit)
    pub fn synchronise_in_range(
        &mut self,
        master: &Airspaces,
        location: &GeoPoint,
        range: f64,
        condition: &dyn Fn(&crate::abstract_airspace::AbstractAirspace) -> bool,
    ) -> bool {
        self.qnh.set(master.qnh.get());
        self.activity_mask.set(master.activity_mask.get());
        self.task_projection = master.task_projection;

        let mut contents_master: Vec<Airspace> = Vec::new();
        for i in master.query_within_range(location, range) {
            if condition(&i.get_airspace().borrow()) {
                contents_master.push(i);
            }
        }
        if compare_airspace_vectors(&contents_master, &self.query_all()) {
            return false;
        }
        for i in self.query_all() {
            i.clear_clearance();
        }
        self.tree.clear();
        self.items.clear();
        for i in contents_master {
            self.insert(i);
        }
        self.serial.increment();
        true
    }
}

/// a.size() == b.size() && std::is_permutation(a, b, Zeigergleichheit)
fn compare_airspace_vectors(a: &[Airspace], b: &[Airspace]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut used = vec![false; b.len()];
    for x in a {
        let mut found = false;
        for (j, y) in b.iter().enumerate() {
            if !used[j] && x == y {
                used[j] = true;
                found = true;
                break;
            }
        }
        if !found {
            return false;
        }
    }
    true
}
