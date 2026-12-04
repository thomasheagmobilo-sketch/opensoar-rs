// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use geo_core::flat::FlatProjection;
use geo_core::GeoPoint;

use super::aat_isoline::AatIsoline;
use super::ordered_task_point::OrderedTaskPoint;
use crate::path_solvers::isoline_crossing_finder::{
    IsolineCrossingFinder, TOLERANCE_ISOLINE_CROSSING,
};

pub struct AatIsolineSegment {
    base: AatIsoline,
    t_up: f64,
    t_down: f64,
}

impl AatIsolineSegment {
    pub fn new(ap: &OrderedTaskPoint, projection: &FlatProjection) -> Self {
        let base = AatIsoline::new(ap, projection);
        let (mut t_up, mut t_down);
        {
            let mut icf_up = IsolineCrossingFinder::new(ap, &base.ell, 0.0, 0.5);
            let mut icf_down = IsolineCrossingFinder::new(ap, &base.ell, -0.5, 0.0);
            t_up = icf_up.solve();
            t_down = icf_down.solve();
        }
        if t_up < -0.5 || t_down < -0.5 {
            t_up = 0.0;
            t_down = 0.0;
            // nur eine Lösung
        }
        Self { base, t_up, t_down }
    }

    pub fn t_up(&self) -> f64 {
        self.t_up
    }

    pub fn t_down(&self) -> f64 {
        self.t_down
    }

    pub fn is_valid(&self) -> bool {
        self.t_up > self.t_down + TOLERANCE_ISOLINE_CROSSING * 2.0
    }

    pub fn parametric(&self, t: f64) -> GeoPoint {
        let r = t * (self.t_up - self.t_down) + self.t_down;
        self.base.ell.parametric(r)
    }
}
