// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! Projection/CompareProjection.hpp + CompareProjection.cpp

use crate::window_projection::WindowProjection;
use geo_core::quadrilateral::GeoQuadrilateral;
use geo_core::GeoPoint;

#[derive(Clone, Copy, Debug)]
pub struct CompareProjection {
    corners: GeoQuadrilateral,
    latitude_cos: f64,
    max_delta: f64,
}

fn simple_distance(a: &GeoPoint, b: &GeoPoint, latitude_cos: f64) -> f64 {
    (a.longitude - b.longitude).as_delta().native_value()
        .hypot((a.latitude - b.latitude).as_delta().native_value() * latitude_cos)
}

impl Default for CompareProjection {
    /// "Geleerter" Zustand: Vergleiche sind immer falsch (`max_delta = -1`). Die Ecken sind im
    /// Original nicht initialisiert und werden nie gelesen, solange `max_delta <= 0`.
    fn default() -> Self {
        Self {
            corners: GeoQuadrilateral {
                top_left: GeoPoint::zero(),
                top_right: GeoPoint::zero(),
                bottom_left: GeoPoint::zero(),
                bottom_right: GeoPoint::zero(),
            },
            latitude_cos: 0.0,
            max_delta: -1.0,
        }
    }
}

impl CompareProjection {
    pub fn new(projection: &WindowProjection) -> Self {
        let corners = projection.get_geo_quadrilateral();
        let latitude_cos = corners.top_left.latitude.fastcosine();
        let max_delta = simple_distance(&corners.top_left, &corners.top_right, latitude_cos)
            / projection.get_screen_size().width as f64;
        Self { corners, latitude_cos, max_delta }
    }

    pub fn clear(&mut self) {
        self.max_delta = -1.0;
    }

    pub fn is_defined(&self) -> bool {
        self.max_delta > 0.0
    }

    /// Nur für Prüftreiber (privat im Original)
    pub fn corners(&self) -> &GeoQuadrilateral {
        &self.corners
    }

    pub fn latitude_cos(&self) -> f64 {
        self.latitude_cos
    }

    pub fn max_delta(&self) -> f64 {
        self.max_delta
    }

    pub fn compare(&self, other: &CompareProjection) -> bool {
        self.max_delta > 0.0
            && simple_distance(&self.corners.top_left, &other.corners.top_left, self.latitude_cos) <= self.max_delta
            && simple_distance(&self.corners.top_right, &other.corners.top_right, self.latitude_cos) <= self.max_delta
            && simple_distance(&self.corners.bottom_left, &other.corners.bottom_left, self.latitude_cos) <= self.max_delta
            && simple_distance(&self.corners.bottom_right, &other.corners.bottom_right, self.latitude_cos) <= self.max_delta
    }

    pub fn compare_projection(&self, projection: &WindowProjection) -> bool {
        self.compare(&CompareProjection::new(projection))
    }

    pub fn compare_and_update(&mut self, other: &CompareProjection) -> bool {
        if self.compare(other) {
            return true;
        }

        *self = *other;
        false
    }

    pub fn compare_and_update_projection(&mut self, projection: &WindowProjection) -> bool {
        self.compare_and_update(&CompareProjection::new(projection))
    }
}
