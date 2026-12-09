// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! Projection/WindowProjection.hpp + WindowProjection.cpp

use std::ops::{Deref, DerefMut};

use crate::dim::{PixelPoint, PixelRect, PixelSize};
use crate::projection::Projection;
use geo_core::quadrilateral::GeoQuadrilateral;
use geo_core::{GeoBounds, GeoPoint};

/// `class WindowProjection : public Projection` (Vererbung über Deref).
#[derive(Clone, Copy)]
pub struct WindowProjection {
    projection: Projection,
    screen_size: PixelSize,
    /// Geografische Darstellung der Bildschirmränder (Zwischenspeicher, `update_screen_bounds`)
    screen_bounds: GeoBounds,
}

impl Deref for WindowProjection {
    type Target = Projection;
    fn deref(&self) -> &Projection {
        &self.projection
    }
}

impl DerefMut for WindowProjection {
    fn deref_mut(&mut self) -> &mut Projection {
        &mut self.projection
    }
}

impl Default for WindowProjection {
    fn default() -> Self {
        Self::new()
    }
}

impl WindowProjection {
    pub fn new() -> Self {
        Self {
            projection: Projection::new(),
            screen_size: PixelSize::default(),
            screen_bounds: GeoBounds::new_default(),
        }
    }

    /// `GeoToScreenIfVisible`
    pub fn geo_to_screen_if_visible(&self, loc: &GeoPoint) -> Option<PixelPoint> {
        if !self.geo_visible(loc) {
            return None;
        }

        let p = self.geo_to_screen(loc);
        if !self.screen_visible(&p) {
            return None;
        }

        Some(p)
    }

    pub fn geo_visible(&self, loc: &GeoPoint) -> bool {
        self.screen_bounds.is_inside_point(*loc)
    }

    pub fn screen_visible(&self, p: &PixelPoint) -> bool {
        self.get_screen_rect().contains_point(*p)
    }

    pub fn set_screen_size(&mut self, new_size: PixelSize) {
        debug_assert!(new_size.width > 0);
        debug_assert!(new_size.height > 0);
        self.screen_size = new_size;
    }

    pub fn set_map_rect(&mut self, rc: &PixelRect) {
        self.set_screen_size(rc.get_size());
    }

    /// `GetMapScale`
    pub fn get_map_scale(&self) -> f64 {
        self.distance_pixels_to_meters(self.get_map_resolution_factor())
    }

    /// `SetScaleFromRadius`: ein zentrierter Kreis mit diesem Radius soll sichtbar sein.
    pub fn set_scale_from_radius(&mut self, radius: f64) {
        let s = self.get_min_screen_distance() as f64 / (radius * 2.0);
        self.set_scale(s);
    }

    pub fn get_screen_size(&self) -> PixelSize {
        self.screen_size
    }

    pub fn get_screen_rect(&self) -> PixelRect {
        PixelRect::from_size(self.get_screen_size())
    }

    pub fn get_screen_center(&self) -> PixelPoint {
        self.get_screen_rect().get_center()
    }

    pub fn get_screen_width_meters(&self) -> f64 {
        self.distance_pixels_to_meters(self.get_screen_size().width as i32)
    }

    /// Länge der größeren Kante in Pixeln
    pub fn get_screen_distance(&self) -> u32 {
        self.get_screen_size().height.max(self.get_screen_size().width)
    }

    /// Länge der kleineren Kante in Pixeln
    pub fn get_min_screen_distance(&self) -> u32 {
        self.get_screen_size().height.min(self.get_screen_size().width)
    }

    pub fn get_screen_distance_meters(&self) -> f64 {
        self.distance_pixels_to_meters(self.get_screen_distance() as i32)
    }

    pub fn get_geo_screen_center(&self) -> GeoPoint {
        self.screen_to_geo(self.get_screen_center())
    }

    pub fn get_screen_bounds(&self) -> &GeoBounds {
        &self.screen_bounds
    }

    pub fn get_geo_quadrilateral(&self) -> GeoQuadrilateral {
        let r = self.get_screen_rect();
        GeoQuadrilateral {
            top_left: self.screen_to_geo(r.get_top_left()),
            top_right: self.screen_to_geo(r.get_top_right()),
            bottom_left: self.screen_to_geo(r.get_bottom_left()),
            bottom_right: self.screen_to_geo(r.get_bottom_right()),
        }
    }

    /// `UpdateScreenBounds`
    pub fn update_screen_bounds(&mut self) {
        if !self.is_valid() {
            return;
        }

        self.screen_bounds = self.get_geo_quadrilateral().get_bounds();
    }

    /// `GetMapResolutionFactor` (protected): `GetMinScreenDistance() / 8`, als int zurückgegeben
    pub fn get_map_resolution_factor(&self) -> i32 {
        (self.get_min_screen_distance() / 8) as i32
    }
}
