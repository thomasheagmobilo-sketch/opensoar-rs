// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Waypoint/LastUsed.cpp (Prozess-weite Liste als Wert; der Treiber legt eine Instanz an)

use std::collections::LinkedList;

#[derive(Default)]
pub struct LastUsedWaypoints {
    waypoint_ids: LinkedList<u32>,
}

impl LastUsedWaypoints {
    pub fn new() -> Self {
        Self::default()
    }

    /// Add(unsigned): vorhandene Einträge entfernen, dann hinten anhängen
    pub fn add(&mut self, waypoint_id: u32) {
        self.waypoint_ids = std::mem::take(&mut self.waypoint_ids).into_iter().filter(|&x| x != waypoint_id).collect();
        self.waypoint_ids.push_back(waypoint_id);
    }

    pub fn get_list(&self) -> &LinkedList<u32> {
        &self.waypoint_ids
    }
}
