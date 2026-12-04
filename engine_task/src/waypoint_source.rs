// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Zugriff der Aufgaben auf die Wegpunktmenge (`Waypoints`), ohne dass
//! `engine_task` von der Wegpunkt-Kiste abhaengt (Zyklus). Die Methoden
//! entsprechen 1:1 den `Waypoints`-Aufrufen in OrderedTask/Unordered/*.

use crate::waypoint::{Waypoint, WaypointPtr};
use geo_core::GeoPoint;

pub trait WaypointSource {
    /// `Waypoints::GetNearestLandable`.
    fn get_nearest_landable(&self, loc: &GeoPoint, range: f64) -> Option<WaypointPtr>;
    /// `Waypoints::VisitWithinRange` (Reihenfolge wie im Original), Besucher bekommt jeden Wegpunkt.
    fn visit_within_range(&self, loc: &GeoPoint, range: f64, visitor: &mut dyn FnMut(&WaypointPtr));
    /// `Waypoints::GetHome`.
    fn get_home(&self) -> Option<WaypointPtr>;
    /// `Waypoints::GenerateTakeoffPoint`.
    fn generate_takeoff_point(&self, loc: &GeoPoint, terrain_alt: f64) -> Waypoint;
    /// `Waypoints::CheckExistsOrAppend`.
    fn check_exists_or_append(&self, wp: WaypointPtr) -> WaypointPtr;
}
