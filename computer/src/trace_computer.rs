// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Computer/TraceComputer.{hpp,cpp}. Der Mutex entfällt (ein Thread, &mut self).

use basis_core::{RoughAltitude, RoughVSpeed};
use engine_trace_wp::trace::{Trace, TracePoint, TracePointVector};
use engine_trace_wp::trace::trace::NULL_TIME;
use geo_core::GeoPoint;
use math_core::sigmoid;

use engine_contest::ContestSettings;
use crate::state::{DerivedInfo, MoreData};

const FULL_TRACE_SIZE: u32 = 1024;
const CONTEST_TRACE_SIZE: u32 = 256;
const SPRINT_TRACE_SIZE: u32 = 128;
/// full_trace_no_thin_time = 2 min
const FULL_TRACE_NO_THIN_TIME: u32 = 120;

/// `TracePoint(const MoreData &basic)` (Engine/Trace/Point.cpp)
pub fn trace_point_from_more_data(basic: &MoreData) -> TracePoint {
    let mut p = TracePoint::new(
        GeoPoint::invalid(),
        basic.time.to_duration() as u32,
        RoughAltitude::from_double(basic.nav_altitude),
        RoughVSpeed::new(basic.netto_vario),
        // double -> uint16_t: bei negativer Höhe (Sigmoid < 0) wie arm64 über int32 (Original: undefiniertes Verhalten)
        (sigmoid(basic.nav_altitude / 100.0) * 256.0) as i32 as u32,
    );
    p.search_point = geo_core::SearchPoint::new(basic.location);
    p.engine_noise_level =
        if basic.engine_noise_level_available.is_valid() { basic.engine_noise_level as u16 } else { 0 };
    p
}

pub struct TraceComputer {
    pub full: Trace,
    pub contest: Trace,
    pub sprint: Trace,
}

impl Default for TraceComputer {
    fn default() -> Self {
        Self::new()
    }
}

impl TraceComputer {
    pub fn new() -> Self {
        Self {
            full: Trace::new(FULL_TRACE_NO_THIN_TIME, NULL_TIME, FULL_TRACE_SIZE),
            contest: Trace::new(0, NULL_TIME, CONTEST_TRACE_SIZE),
            sprint: Trace::new(0, 120 * 60, SPRINT_TRACE_SIZE),
        }
    }

    pub fn reset(&mut self) {
        self.full.clear();
        self.contest.clear();
        self.sprint.clear();
    }

    /// LockedCopyTo(v): alle Punkte der vollen Spur
    pub fn locked_copy_to(&self, v: &mut TracePointVector) {
        self.full.get_points(v);
    }

    /// LockedCopyTo(v, min_time, location, resolution)
    pub fn locked_copy_to_resolution(&self, v: &mut TracePointVector, min_time: u32, location: &GeoPoint, resolution: f64) {
        self.full.get_points_resolution(v, min_time, location, resolution);
    }

    pub fn update(&mut self, contest: &ContestSettings, basic: &MoreData, calculated: &DerivedInfo) {
        // Zeitsprünge behandelt die Klasse Trace
        if !basic.time_available.is_valid()
            || !basic.location_available.is_valid()
            || !basic.nav_altitude_available()
            || !calculated.flight.flying
        {
            return;
        }
        let point = trace_point_from_more_data(basic);
        self.full.push_back(&point);
        // nur der Wettbewerb braucht trace_sprint
        if contest.enable {
            self.sprint.push_back(&point);
            self.contest.push_back(&point);
        }
    }
}

#[cfg(test)]
mod tests_k12 {
    use super::*;

    #[test]
    fn default_ist_new() {
        let t = TraceComputer::default();
        assert_eq!(t.full.size(), 0);
        assert_eq!(t.contest.size(), 0);
        assert_eq!(t.sprint.size(), 0);
    }
}
