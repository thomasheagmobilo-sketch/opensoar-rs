// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! FLARM/Details.cpp/.hpp (namespace FlarmDetails). Die Funktionen, die im Original nur per assert auf
//! `traffic_databases != nullptr` bauen, setzen die Datenbank voraus (sonst Panik statt undefiniertem Verhalten).
use crate::flarmnet::FlarmNetRecord;
use crate::global::FlarmGlobal;

pub fn lookup_record(g: &FlarmGlobal, id: u32) -> Option<&FlarmNetRecord> {
    g.traffic_databases.as_ref()?.flarm_net.find_record_by_id(id)
}

/// LookupCallsign: Name aus der Namensdatei, sonst Rufzeichen aus FlarmNet
pub fn lookup_callsign(g: &FlarmGlobal, id: u32) -> Option<Vec<u8>> {
    g.traffic_databases.as_ref()?.find_name_by_id(id)
}

pub fn lookup_id(g: &FlarmGlobal, cn: &[u8]) -> u32 {
    g.traffic_databases.as_ref().expect("traffic_databases").find_id_by_name(cn)
}

pub fn add_secondary_item(g: &mut FlarmGlobal, id: u32, name: &[u8]) -> bool {
    g.traffic_databases.as_mut().expect("traffic_databases").flarm_names.set(id, name)
}

pub fn find_ids_by_call_sign(g: &FlarmGlobal, cn: &[u8], size: u32) -> Vec<u32> {
    g.traffic_databases.as_ref().expect("traffic_databases").find_ids_by_name(cn, size)
}
