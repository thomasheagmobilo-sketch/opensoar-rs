// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! ContestTrace.hpp und Solvers/Cast.hpp

use engine_trace_wp::trace::TracePoint;
use geo_core::GeoPoint;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ContestTracePoint {
    /// std::chrono::duration<unsigned>: Sekunden als u32
    pub time: u32,
    pub location: GeoPoint,
}

impl ContestTracePoint {
    /// Im Original nicht initialisiert (`= default`); hier ein gelöschter Punkt
    pub fn new() -> Self {
        Self { time: u32::MAX, location: GeoPoint::zero() }
    }

    pub fn clear(&mut self) {
        self.time = u32::MAX;
    }

    pub fn is_defined(&self) -> bool {
        self.time != u32::MAX
    }

    pub fn get_time(&self) -> u32 {
        self.time
    }

    pub fn is_older_than(&self, other: &ContestTracePoint) -> bool {
        self.time < other.time
    }

    pub fn is_newer_than(&self, other: &ContestTracePoint) -> bool {
        self.time > other.time
    }

    pub fn delta_time(&self, previous: &ContestTracePoint) -> u32 {
        debug_assert!(!self.is_older_than(previous));
        self.time.wrapping_sub(previous.time)
    }

    pub fn get_location(&self) -> &GeoPoint {
        &self.location
    }

    pub fn distance_to(&self, other: &GeoPoint) -> f64 {
        self.location.distance(other)
    }
}

impl Default for ContestTracePoint {
    fn default() -> Self {
        Self::new()
    }
}

/// Solvers/Cast.hpp: ContestTracePoint(const TracePoint &src)
impl From<&TracePoint> for ContestTracePoint {
    fn from(src: &TracePoint) -> Self {
        Self { time: src.get_time(), location: src.get_location() }
    }
}

/// TrivialArray<ContestTracePoint, 10>
pub type ContestTraceVector = Vec<ContestTracePoint>;
