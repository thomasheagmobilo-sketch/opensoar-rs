// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use engine_glide::AircraftState;
use geo_core::GeoEllipse;
use math_core::ZeroFinder;

use crate::ordered::OrderedTaskPoint;

/// `TOLERANCE_ISOLINE_CROSSING` (Engine/Util/Tolerances.hpp).
pub const TOLERANCE_ISOLINE_CROSSING: f64 = 0.001;

pub struct IsolineCrossingFinder<'a> {
    xmin: f64,
    xmax: f64,
    aap: &'a OrderedTaskPoint,
    ell: &'a GeoEllipse,
}

impl<'a> IsolineCrossingFinder<'a> {
    pub fn new(aap: &'a OrderedTaskPoint, ell: &'a GeoEllipse, xmin: f64, xmax: f64) -> Self {
        Self {
            xmin,
            xmax,
            aap,
            ell,
        }
    }

    pub fn valid(&self, _t: f64) -> bool {
        // C++: "this is broken, so assume it's ok for now"
        true
    }

    pub fn solve(&mut self) -> f64 {
        let sol = self.find_zero((self.xmax + self.xmin) / 2.0);
        if self.valid(sol) {
            sol
        } else {
            -1.0
        }
    }
}

impl ZeroFinder for IsolineCrossingFinder<'_> {
    fn xmin(&self) -> f64 {
        self.xmin
    }
    fn xmax(&self) -> f64 {
        self.xmax
    }
    fn tolerance(&self) -> f64 {
        TOLERANCE_ISOLINE_CROSSING
    }
    fn f(&mut self, t: f64) -> f64 {
        let a = self.ell.parametric(t);
        let mut s = AircraftState::blank();
        s.location = a;
        (if self.aap.is_in_sector(&s) { 1.0 } else { -1.0 }) - t.abs()
    }
}
