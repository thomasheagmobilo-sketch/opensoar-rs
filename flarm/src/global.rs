// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! FLARM/Global.cpp/.hpp: das Original hält einen globalen Zeiger `traffic_databases`. Hier ein Wert,
//! den der Aufrufer besitzt (kein globaler Zustand); `None` entspricht nullptr.
use crate::traffic_databases::TrafficDatabases;

#[derive(Default)]
pub struct FlarmGlobal {
    pub traffic_databases: Option<TrafficDatabases>,
}
