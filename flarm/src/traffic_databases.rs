// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! FLARM/TrafficDatabases.cpp/.hpp
use crate::color::{FlarmColor, FlarmColorDatabase};
use crate::flarmnet::FlarmNetDatabase;
use crate::name_database::FlarmNameDatabase;

#[derive(Clone, Debug, Default)]
pub struct TrafficDatabases {
    pub flarm_colors: FlarmColorDatabase,
    pub flarm_names: FlarmNameDatabase,
    pub flarm_net: FlarmNetDatabase,
    pub team_flarm_id: u32,
}

impl TrafficDatabases {
    /// GetColor: gespeicherte Farbe, sonst Grün für die Team-Id (auch wenn diese 0 ist und die Id 0)
    pub fn get_color(&self, id: u32) -> FlarmColor {
        let mut color = self.flarm_colors.get(id);
        if color == FlarmColor::None && id == self.team_flarm_id {
            color = FlarmColor::Green;
        }
        color
    }

    /// FindNameById: Namensdatei vor FlarmNet-Rufzeichen
    pub fn find_name_by_id(&self, id: u32) -> Option<Vec<u8>> {
        if let Some(n) = self.flarm_names.get_by_id(id) {
            return Some(n.to_vec());
        }
        self.flarm_net.find_record_by_id(id).map(|r| r.callsign.as_bytes().to_vec())
    }

    pub fn find_id_by_name(&self, name: &[u8]) -> u32 {
        let id = self.flarm_names.get_by_name(name);
        if crate::id::is_defined(id) {
            return id;
        }
        match self.flarm_net.find_first_record_by_call_sign(name) {
            Some(r) => r.get_id(),
            None => 0,
        }
    }

    pub fn find_ids_by_name(&self, name: &[u8], max: u32) -> Vec<u32> {
        let mut out = self.flarm_names.get_ids(name, max);
        let n = out.len() as u32;
        if n < max {
            out.extend(self.flarm_net.find_ids_by_call_sign(name, max - n));
        }
        out
    }
}
