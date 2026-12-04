// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::flat::{FlatEllipse, FlatProjection};
use crate::GeoPoint;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GeoEllipse {
    pub projection: FlatProjection,
    pub ell: FlatEllipse,
}

impl GeoEllipse {
    pub fn new(
        f1: &GeoPoint,
        f2: &GeoPoint,
        p: &GeoPoint,
        projection: &FlatProjection,
    ) -> Self {
        Self {
            projection: *projection,
            ell: FlatEllipse::new(
                projection.project_float(f1),
                projection.project_float(f2),
                projection.project_float(p),
            ),
        }
    }

    pub fn parametric(&self, t: f64) -> GeoPoint {
        let fp = self.ell.parametric(t);
        self.projection.unproject_float(fp)
    }

    pub fn intersect_extended(&self, p: &GeoPoint) -> Option<(GeoPoint, GeoPoint)> {
        let pf = self.projection.project_float(p);
        self.ell
            .intersect_extended(pf)
            .map(|(i1, i2)| {
                (
                    self.projection.unproject_float(i1),
                    self.projection.unproject_float(i2),
                )
            })
    }
}
