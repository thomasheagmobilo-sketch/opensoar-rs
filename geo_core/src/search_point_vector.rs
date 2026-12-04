// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use std::ops::{Deref, DerefMut};

use crate::convex_hull::{graham_scan, polygon_interior};
use crate::flat::{FlatBoundingBox, FlatGeoPoint, FlatProjection, FlatRay};
use crate::{GeoBounds, GeoPoint, SearchPoint};

#[derive(Clone, Debug, PartialEq)]
pub struct SearchPointVector {
    pub points: Vec<SearchPoint>,
}

impl SearchPointVector {
    pub fn new() -> Self {
        Self { points: Vec::new() }
    }

    pub fn prune_interior(&mut self) -> bool {
        graham_scan::prune_interior(self, -1.0)
    }

    pub fn thin_to_size(&mut self, max_size: u32) -> bool {
        let tolerance = 1.0e-8;
        let mut i = 2.0;
        let mut retval = false;
        while self.len() > max_size as usize {
            retval |= graham_scan::prune_interior(self, tolerance * i);
            i *= i;
        }
        retval
    }

    pub fn project(&mut self, projection: &FlatProjection) {
        for point in &mut self.points {
            point.project(projection);
        }
    }

    pub fn nearest_point(&self, p3: &FlatGeoPoint) -> FlatGeoPoint {
        if self.points.is_empty() {
            return *p3;
        }

        if self.points.len() == 1 {
            return self.points[0].flat_location;
        }

        let mut distance_min = u32::MAX;
        let mut point_best = FlatGeoPoint::default();

        for i in 0..self.points.len() {
            let pa = self.segment_nearest_point(i, p3);
            let d_this = p3.distance_squared(&pa);
            if d_this < distance_min {
                distance_min = d_this;
                point_best = pa;
            }
        }

        point_best
    }

    fn segment_nearest_point(&self, i: usize, p3: &FlatGeoPoint) -> FlatGeoPoint {
        let next = if i + 1 == self.points.len() {
            0
        } else {
            i + 1
        };
        nearest_point(
            &self.points[i].flat_location,
            &self.points[next].flat_location,
            p3,
        )
    }

    pub fn nearest_index_convex(&self, p3: &FlatGeoPoint) -> Option<usize> {
        let mut distance_min = 0u32.wrapping_sub(1);
        let mut best = None;

        for (i, point) in self.points.iter().enumerate() {
            let d_this = p3.distance_squared(&point.flat_location);
            if d_this < distance_min {
                distance_min = d_this;
                best = Some(i);
            }
        }

        best
    }

    pub fn intersects_with(&self, ray: &FlatRay) -> bool {
        for i in 0..self.points.len().saturating_sub(1) {
            let segment = FlatRay::new(
                self.points[i].flat_location,
                self.points[i + 1].flat_location,
            );
            if segment.intersects_distinct(ray) {
                return true;
            }
        }
        false
    }

    pub fn calculate_boundingbox(&self) -> FlatBoundingBox {
        if self.points.is_empty() {
            return FlatBoundingBox::new(FlatGeoPoint::new(0, 0), FlatGeoPoint::new(0, 0));
        }

        let mut bb = FlatBoundingBox::new(self.points[0].flat_location, self.points[0].flat_location);
        for point in &self.points {
            bb.expand(point.flat_location);
        }
        bb.expand_by_one();
        bb
    }

    pub fn calculate_geo_bounds(&self) -> GeoBounds {
        let mut bb = GeoBounds::invalid();
        for point in &self.points {
            bb.extend(point.location);
        }
        bb
    }

    /// Original SearchPointVector.cpp NextCircular/PreviousCircular: auf leerem Vektor im
    /// Original UB (Iterator hinter end); hier ohne eigenen Zweig 0.
    pub fn next_circular(&self, i: usize) -> usize {
        if i + 1 >= self.points.len() {
            0
        } else {
            i + 1
        }
    }

    pub fn previous_circular(&self, i: usize) -> usize {
        if i == 0 {
            self.points.len().saturating_sub(1)
        } else {
            i - 1
        }
    }

    pub fn is_inside_geo(&self, point: &GeoPoint) -> bool {
        polygon_interior::polygon_interior_geo(point, &self.points)
    }

    pub fn is_inside_flat(&self, point: &FlatGeoPoint) -> bool {
        polygon_interior::polygon_interior_flat(point, &self.points)
    }
}

impl Deref for SearchPointVector {
    type Target = Vec<SearchPoint>;

    fn deref(&self) -> &Self::Target {
        &self.points
    }
}

impl DerefMut for SearchPointVector {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.points
    }
}

impl From<Vec<SearchPoint>> for SearchPointVector {
    fn from(points: Vec<SearchPoint>) -> Self {
        Self { points }
    }
}

impl Default for SearchPointVector {
    fn default() -> Self {
        Self::new()
    }
}

fn nearest_point(p1: &FlatGeoPoint, p2: &FlatGeoPoint, p3: &FlatGeoPoint) -> FlatGeoPoint {
    let p12 = *p2 - *p1;
    let rsq = p12.dot_product(p12) as f64;
    if rsq <= 0.0 {
        return *p1;
    }

    let p13 = *p3 - *p1;
    let numerator = p13.dot_product(p12) as f64;

    if numerator <= 0.0 {
        *p1
    } else if numerator >= rsq {
        *p2
    } else {
        let t = numerator / rsq;
        *p1 + p12.scaled(t)
    }
}
