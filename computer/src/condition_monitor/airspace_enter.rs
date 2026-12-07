// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Computer/ConditionMonitor/AirspaceEnterMonitor.{hpp,cpp}, MoreConditionMonitors.{hpp,cpp}

use std::collections::BTreeMap;
use std::rc::Rc;

use engine_airspace::airspace::AirspacePtr;
use engine_airspace::serial::Serial;
use engine_airspace::warning_manager::AirspaceWarningManager;
use nmea::info::NmeaInfo;

use crate::events::{Event, Gce};
use crate::settings::ComputerSettings;
use crate::state::DerivedInfo;

/// std::set<ConstAirspacePtr>: sortiert nach Zeigeradresse (std::less auf shared_ptr), der
/// Zeiger selbst bleibt im Satz erhalten (hält den Luftraum am Leben wie das shared_ptr).
type AirspaceSet = BTreeMap<usize, AirspacePtr>;

fn key(p: &AirspacePtr) -> usize {
    Rc::as_ptr(p) as *const u8 as usize
}

/// Does the "current" set contain at least one item that is not
/// present in the "previous" set?
fn contains_new_item(current: &AirspaceSet, previous: &AirspaceSet) -> bool {
    let mut p = previous.keys();
    let mut pk = p.next();
    for c in current.keys() {
        loop {
            match pk {
                // this item does not exist in the "previous" set
                None => return true,
                Some(pv) if c < pv => return true,
                Some(pv) => {
                    #[allow(clippy::nonminimal_bool)] // Struktur des Originals beibehalten
                    if !(pv < c) {
                        // both are equal: found it
                        break;
                    }
                    // this "previous" item is no longer present in "current": skip it
                    pk = p.next();
                    let _ = pv;
                }
            }
        }
        // ++p (Schleifenkopf des Originals)
        pk = p.next();
    }
    // found matches for all "current" items in "previous"
    false
}

fn collect_near_airspaces(warnings: &AirspaceWarningManager) -> AirspaceSet {
    let mut result = AirspaceSet::new();
    for i in warnings.iter() {
        if i.is_active() {
            let a = i.get_airspace_ptr();
            result.entry(key(&a)).or_insert(a);
        }
    }
    result
}

fn collect_inside_airspaces(warnings: &AirspaceWarningManager) -> AirspaceSet {
    let mut result = AirspaceSet::new();
    for i in warnings.iter() {
        if i.is_inside() && i.is_active() {
            let a = i.get_airspace_ptr();
            result.entry(key(&a)).or_insert(a);
        }
    }
    result
}

pub struct AirspaceEnterMonitor {
    last_near: AirspaceSet,
    last_inside: AirspaceSet,
    last_serial: Serial,
}

impl AirspaceEnterMonitor {
    pub fn new() -> Self {
        Self { last_near: AirspaceSet::new(), last_inside: AirspaceSet::new(), last_serial: Serial::default() }
    }

    fn update_manager(&mut self, warnings: &AirspaceWarningManager, events: &mut Vec<Event>) {
        let serial = warnings.get_serial();
        if serial == self.last_serial {
            // no change
            return;
        }

        let near = collect_near_airspaces(warnings);
        if contains_new_item(&near, &self.last_near) {
            events.push(Event::Gce(Gce::AirspaceNear));
        }

        let inside = collect_inside_airspaces(warnings);
        if contains_new_item(&inside, &self.last_inside) {
            events.push(Event::Gce(Gce::AirspaceEnter));
        }

        self.last_serial = serial;
        self.last_near = near;
        self.last_inside = inside;
    }

    pub fn update(
        &mut self,
        _basic: &NmeaInfo,
        _calculated: &DerivedInfo,
        _settings: &ComputerSettings,
        warnings: &AirspaceWarningManager,
        events: &mut Vec<Event>,
    ) {
        self.update_manager(warnings, events);
    }
}

impl Default for AirspaceEnterMonitor {
    fn default() -> Self {
        Self::new()
    }
}

/// MoreConditionMonitors
pub struct MoreConditionMonitors {
    pub airspace_enter: AirspaceEnterMonitor,
}

impl MoreConditionMonitors {
    pub fn new() -> Self {
        Self { airspace_enter: AirspaceEnterMonitor::default() }
    }

    pub fn update(
        &mut self,
        basic: &NmeaInfo,
        calculated: &DerivedInfo,
        settings: &ComputerSettings,
        warnings: &AirspaceWarningManager,
        events: &mut Vec<Event>,
    ) {
        self.airspace_enter.update(basic, calculated, settings, warnings, events);
    }
}

impl Default for MoreConditionMonitors {
    fn default() -> Self {
        Self::new()
    }
}
