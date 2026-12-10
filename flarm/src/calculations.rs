// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! FLARM/Calculations.cpp/.hpp: Mittelwert der Steigrate (30 s) je Flarm-Id.
use basis_core::TimeStamp;
use computer::climb_average_calculator::ClimbAverageCalculator;
use std::collections::BTreeMap;

#[derive(Default)]
pub struct FlarmCalculations {
    /// std::map<FlarmId, ClimbAverageCalculator>: operator[] legt wertinitialisiert (alles 0) an
    pub average_calculator_map: BTreeMap<u32, ClimbAverageCalculator>,
}

impl FlarmCalculations {
    pub fn average_30s(&mut self, id: u32, time: TimeStamp, altitude: f64) -> f64 {
        let item = self.average_calculator_map.entry(id).or_insert_with(ClimbAverageCalculator::zeroed);
        item.get_average(time, altitude, 30.0)
    }

    pub fn clean_up(&mut self, now: TimeStamp) {
        const MAX_AGE: f64 = 60.0;
        self.average_calculator_map.retain(|_, v| !v.expired(now, MAX_AGE));
    }
}
