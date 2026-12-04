// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Übersetzung von Engine/Trace/Vector.{hpp,cpp}
//! Abweichung: `TracePointerVector` (std::vector<const TracePoint*>) enthält hier Wertkopien,
//! weil Zeiger ohne unsafe nicht abbildbar sind; der Inhalt zum Zeitpunkt des Abrufs ist gleich.

use super::point::TracePoint;
use geo_core::GeoBounds;

#[derive(Clone, Debug, Default)]
pub struct TracePointVector(pub Vec<TracePoint>);

impl TracePointVector {
    pub fn new() -> Self {
        Self(Vec::new())
    }

    pub fn scan_bounds(&self, bounds: &mut GeoBounds) {
        for i in &self.0 {
            bounds.extend(i.get_location());
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct TracePointerVector(pub Vec<TracePoint>);

impl TracePointerVector {
    pub fn new() -> Self {
        Self(Vec::new())
    }
}
