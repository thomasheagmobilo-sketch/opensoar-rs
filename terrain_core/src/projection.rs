// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! RasterProjection.hpp/.cpp.

use crate::types::{SUBPIXEL_BITS, SignedRasterLocation};
use geo_core::fai_sphere::REARTH;
use geo_core::geo_bounds::GeoBounds;
use geo_core::geo_point::GeoPoint;
use math_core::angle::Angle;

#[derive(Clone, Copy, Debug, Default)]
pub struct RasterProjection {
    pub left: i32,
    pub top: i32,
    pub x_scale: f64,
    pub y_scale: f64,
}

impl RasterProjection {
    pub fn new() -> Self {
        Self::default()
    }

    /// `Set(bounds, size)`; `size` ist die Feingröße (x, y).
    pub fn set(&mut self, bounds: &GeoBounds, size_x: u32, size_y: u32) {
        self.x_scale = size_x as f64 / bounds.get_width().native_value();
        self.left = self.angle_to_width(bounds.get_west());
        self.y_scale = size_y as f64 / bounds.get_height().native_value();
        self.top = self.angle_to_height(bounds.get_north());
    }

    pub fn width_to_angle(&self, pixels: f64) -> Angle {
        Angle::native(pixels / self.x_scale)
    }
    pub fn height_to_angle(&self, pixels: f64) -> Angle {
        Angle::native(pixels / self.y_scale)
    }
    pub fn angle_to_width(&self, angle: Angle) -> i32 {
        (angle.native_value() * self.x_scale) as i32
    }
    pub fn angle_to_height(&self, angle: Angle) -> i32 {
        (angle.native_value() * self.y_scale) as i32
    }

    pub fn project_fine(&self, loc: &GeoPoint) -> SignedRasterLocation {
        SignedRasterLocation::new(
            self.angle_to_width(loc.longitude).wrapping_sub(self.left),
            self.top.wrapping_sub(self.angle_to_height(loc.latitude)),
        )
    }

    pub fn unproject_fine(&self, c: SignedRasterLocation) -> GeoPoint {
        GeoPoint::new(
            self.width_to_angle(c.x.wrapping_add(self.left) as f64),
            self.height_to_angle(self.top.wrapping_sub(c.y) as f64),
        )
    }

    pub fn project_coarse(&self, loc: &GeoPoint) -> SignedRasterLocation {
        self.project_fine(loc).shr(SUBPIXEL_BITS)
    }

    pub fn unproject_coarse(&self, c: SignedRasterLocation) -> GeoPoint {
        self.unproject_fine(c.shl(SUBPIXEL_BITS))
    }

    pub fn project_coarse_round(&self, loc: &GeoPoint) -> SignedRasterLocation {
        self.project_fine(loc).rounding_right_shift(SUBPIXEL_BITS)
    }

    pub fn fine_pixel_distance(&self, location: &GeoPoint, pixels: u32) -> f64 {
        const FACTOR: f64 = 256.0;
        let mut distance = self.width_to_angle(std::f64::consts::SQRT_2 * FACTOR * pixels as f64);
        let mut p = GeoPoint::new(location.longitude + distance, location.latitude);
        let x = location.distance_s(&p);
        distance = self.height_to_angle(std::f64::consts::SQRT_2 * FACTOR * pixels as f64);
        p = GeoPoint::new(location.longitude, location.latitude + distance);
        let y = location.distance_s(&p);
        let m = if x < y { y } else { x };
        m / FACTOR
    }

    pub fn coarse_pixel_distance(&self, location: &GeoPoint, pixels: u32) -> f64 {
        self.fine_pixel_distance(location, pixels << SUBPIXEL_BITS)
    }

    pub fn distance_pixels_fine(&self, distance: f64) -> u32 {
        let angle = Angle::radians(distance / REARTH);
        self.angle_to_height(angle) as u32
    }

    pub fn distance_pixels_coarse(&self, distance: f64) -> u32 {
        self.distance_pixels_fine(distance) >> SUBPIXEL_BITS
    }
}
