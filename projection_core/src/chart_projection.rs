// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! Projection/ChartProjection.hpp + ChartProjection.cpp
//!
//! `Set(rc, const OrderedTaskPoint &point)` liest die Grenzen über `point.ScanBounds(bounds)`
//! (Engine/Task) und ruft dann `Set(rc, TaskProjection(bounds), 1.3)`; hier ist das
//! `set_bounds(rc, bounds)` (das ScanBounds-Ergebnis wird übergeben).

use std::ops::{Deref, DerefMut};

use crate::dim::PixelRect;
use crate::window_projection::WindowProjection;
use geo_core::flat::task_projection::TaskProjection;
use geo_core::{GeoBounds, GeoPoint};

#[derive(Clone, Copy, Default)]
pub struct ChartProjection {
    window: WindowProjection,
}

impl Deref for ChartProjection {
    type Target = WindowProjection;
    fn deref(&self) -> &WindowProjection {
        &self.window
    }
}

impl DerefMut for ChartProjection {
    fn deref_mut(&mut self) -> &mut WindowProjection {
        &mut self.window
    }
}

impl ChartProjection {
    pub fn new() -> Self {
        Self { window: WindowProjection::new() }
    }

    /// `ChartProjection(rc, task_projection, radius_factor=1.1)`
    pub fn from_task_projection(rc: &PixelRect, task_projection: &TaskProjection, radius_factor: f64) -> Self {
        let mut p = Self::new();
        p.set(rc, task_projection, radius_factor);
        p
    }

    /// `Set(rc, task_projection, radius_factor)`
    pub fn set(&mut self, rc: &PixelRect, task_projection: &TaskProjection, radius_factor: f64) {
        let center = task_projection.projection.get_center();
        let radius = (10000.0_f64).max_cpp(task_projection.approx_radius() * radius_factor);
        self.set_center_radius(rc, &center, radius);
    }

    /// Ersatz für `Set(rc, const OrderedTaskPoint &point)`: Grenzen kommen bereits fertig herein.
    pub fn set_bounds(&mut self, rc: &PixelRect, bounds: GeoBounds) {
        self.set(rc, &TaskProjection::new(bounds), 1.3);
    }

    /// `Set(rc, center, radius)` (private)
    fn set_center_radius(&mut self, rc: &PixelRect, center: &GeoPoint, radius: f64) {
        self.set_map_rect(rc);
        self.set_scale_from_radius(radius);
        self.set_geo_location(*center);
        self.set_screen_origin(rc.get_center());
        self.update_screen_bounds();
    }
}

/// `std::max(a, b)` der C++-Standardbibliothek: `(a < b) ? b : a` (bei NaN anders als `f64::max`).
trait MaxCpp {
    fn max_cpp(self, b: f64) -> f64;
}

impl MaxCpp for f64 {
    fn max_cpp(self, b: f64) -> f64 {
        if self < b { b } else { self }
    }
}
