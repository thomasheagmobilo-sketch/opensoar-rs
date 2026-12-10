// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Airspace/ProtectedAirspaceWarningManager.{hpp,cpp} und Airspace/AirspaceWarningCopy.hpp.
// Der Guard mit Sperren (Lease/ExclusiveLease) entfällt: der Wrapper ruft den Manager direkt auf.

use engine_airspace::airspace::AirspacePtr;
use engine_airspace::serial::Serial;
use engine_airspace::warning::AirspaceWarning;
use engine_airspace::warning_manager::AirspaceWarningManager;
use geo_core::GeoPoint;
use geo_core::flat::FlatProjection;
use std::rc::Rc;

/// Kapazität von ids_inside, ids_warning und ids_acked (StaticArray<const AbstractAirspace *,64>).
pub const MAX_IDS: usize = 64;
/// Kapazität von locations (StaticArray<GeoPoint,32>).
pub const MAX_LOCATIONS: usize = 32;

/// class ProtectedAirspaceWarningManager: Wrapper um den Warnmanager (ohne Sperren).
pub struct ProtectedAirspaceWarningManager<'m, 'a> {
    awm: &'m mut AirspaceWarningManager<'a>,
}

impl<'m, 'a> ProtectedAirspaceWarningManager<'m, 'a> {
    pub fn new(awm: &'m mut AirspaceWarningManager<'a>) -> Self {
        Self { awm }
    }

    /// Lease: lesender Zugriff auf den Manager
    pub fn lease(&self) -> &AirspaceWarningManager<'a> {
        self.awm
    }

    pub fn get_projection(&self) -> &FlatProjection {
        self.awm.get_projection()
    }

    pub fn clear(&mut self) {
        self.awm.clear();
    }

    pub fn acknowledge_all(&mut self) {
        self.awm.acknowledge_all();
    }

    pub fn get_ack_day(&self, airspace: &AirspacePtr) -> bool {
        self.awm.get_ack_day(airspace)
    }

    pub fn acknowledge_day(&mut self, airspace: &AirspacePtr, set: bool) {
        self.awm.acknowledge_day(airspace, set);
    }

    pub fn acknowledge_warning(&mut self, airspace: &AirspacePtr, set: bool) {
        self.awm.acknowledge_warning(airspace, set);
    }

    pub fn acknowledge_inside(&mut self, airspace: &AirspacePtr, set: bool) {
        self.awm.acknowledge_inside(airspace, set);
    }

    pub fn acknowledge(&mut self, airspace: &AirspacePtr) {
        self.awm.acknowledge(airspace);
    }

    pub fn is_empty(&self) -> bool {
        self.awm.empty()
    }

    /// Kopie der Warnung mit der höchsten Priorität, `None` ohne Warnung.
    pub fn get_top_warning(&self) -> Option<AirspaceWarning> {
        self.awm.iter().next().cloned()
    }
}

/// StaticArray::checked_append: bei vollem Feld verwerfen (false).
fn checked_append<T>(v: &mut Vec<T>, max: usize, value: T) -> bool {
    if v.len() == max {
        return false;
    }
    v.push(value);
    true
}

/// class AirspaceWarningCopy: Momentaufnahme der Warnliste (Luftraumkennungen sind die Zeiger).
#[derive(Default)]
pub struct AirspaceWarningCopy {
    ids_inside: Vec<*const ()>,
    ids_warning: Vec<*const ()>,
    ids_acked: Vec<*const ()>,
    locations: Vec<GeoPoint>,
    serial: Serial,
}

fn id_of(p: &AirspacePtr) -> *const () {
    Rc::as_ptr(p) as *const ()
}

impl AirspaceWarningCopy {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get_serial(&self) -> Serial {
        self.serial
    }

    pub fn visit_warning(&mut self, as_: &AirspaceWarning) {
        let id = id_of(&as_.get_airspace_ptr());
        if as_.is_inside() {
            checked_append(&mut self.ids_inside, MAX_IDS, id);
        } else if as_.is_warning() {
            checked_append(&mut self.ids_warning, MAX_IDS, id);
            checked_append(&mut self.locations, MAX_LOCATIONS, as_.get_solution().location);
        }

        if !as_.is_ack_expired() {
            checked_append(&mut self.ids_acked, MAX_IDS, id);
        }
    }

    pub fn visit_manager(&mut self, awm: &AirspaceWarningManager) {
        self.serial = awm.get_serial();
        for i in awm.iter() {
            self.visit_warning(i);
        }
    }

    pub fn visit_protected(&mut self, awm: &ProtectedAirspaceWarningManager) {
        self.visit_manager(awm.lease());
    }

    pub fn get_locations(&self) -> &[GeoPoint] {
        &self.locations
    }

    pub fn has_warning(&self, as_: &AirspacePtr) -> bool {
        as_.borrow().is_active() && self.ids_warning.contains(&id_of(as_))
    }

    pub fn is_acked(&self, as_: &AirspacePtr) -> bool {
        !as_.borrow().is_active() || self.ids_acked.contains(&id_of(as_))
    }

    pub fn is_inside(&self, as_: &AirspacePtr) -> bool {
        as_.borrow().is_active() && self.ids_inside.contains(&id_of(as_))
    }
}
