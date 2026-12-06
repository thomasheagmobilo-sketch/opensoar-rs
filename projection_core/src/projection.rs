// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! Projection/Projection.hpp + Projection.cpp: Umrechnung zwischen Geo- und Bildschirmkoordinaten.

use crate::dim::PixelPoint;
use geo_core::{FAISphere::REARTH, GeoPoint};
use math_core::fast_rotation::{FastIntegerRotation, FastRowRotation};
use math_core::{Angle, uround};

#[derive(Clone, Copy)]
pub struct Projection {
    /// Geografische Position, auf die der Bildschirmursprung abgebildet wird
    geo_location: GeoPoint,
    /// Drehpunkt der Bildschirmdrehung (und Abbild von `geo_location`)
    screen_origin: PixelPoint,
    screen_angle: Angle,
    screen_rotation: FastIntegerRotation,
    /// Erdradius in Bildschirmpunkten (px)
    draw_scale: f64,
    /// Kehrwert von `draw_scale`
    inv_draw_scale: f64,
    /// Maßstab in px/m
    scale: f64,
}

impl Default for Projection {
    fn default() -> Self {
        Self::new()
    }
}

impl Projection {
    /// `Projection::Projection()`: `SetScale(1)`
    pub fn new() -> Self {
        let mut p = Self {
            geo_location: GeoPoint::invalid(),
            screen_origin: PixelPoint::new(0, 0),
            screen_angle: Angle::zero(),
            screen_rotation: FastIntegerRotation::new(),
            draw_scale: 0.0,
            inv_draw_scale: 0.0,
            scale: 0.0,
        };
        p.set_scale(1.0);
        p
    }

    pub fn is_valid(&self) -> bool {
        self.geo_location.is_valid()
    }

    pub fn get_scale(&self) -> f64 {
        self.scale
    }

    /// Nur für Prüftreiber: `draw_scale` (privat im Original, dort per -fno-access-control gelesen).
    pub fn draw_scale(&self) -> f64 {
        self.draw_scale
    }

    /// Nur für Prüftreiber: `inv_draw_scale`.
    pub fn inv_draw_scale(&self) -> f64 {
        self.inv_draw_scale
    }

    /// Nur für Prüftreiber: Rohwerte (cost, sint) der Ganzzahl-Drehung (Festkomma, 1024 = 1).
    pub fn rotation_cost_sint(&self) -> (i32, i32) {
        let r = self.screen_rotation.rotate_raw(PixelPoint::new(1, 0));
        (r.x, r.y)
    }

    /// `SetScale`: Maßstab in px/m
    pub fn set_scale(&mut self, scale: f64) {
        self.scale = scale;
        // Erdradius in Pixeln
        self.draw_scale = REARTH * scale;
        // Kehrwert für schnellere Rechnung
        self.inv_draw_scale = 1. / self.draw_scale;
    }

    /// `DistancePixelsToMeters(const int x)`
    pub fn distance_pixels_to_meters(&self, x: i32) -> f64 {
        x as f64 / self.get_scale()
    }

    pub fn distance_meters_to_pixels(&self, distance: f64) -> f64 {
        distance * self.get_scale()
    }

    /// `PixelsToAngle(int)`
    pub fn pixels_to_angle(&self, pixels: i32) -> Angle {
        Angle::radians(pixels as f64 * self.inv_draw_scale)
    }

    pub fn angle_to_pixels(&self, angle: Angle) -> f64 {
        angle.radians_value() * self.draw_scale
    }

    /// `ScreenToGeo`
    pub fn screen_to_geo(&self, src: PixelPoint) -> GeoPoint {
        let diff = PixelPoint::new(
            src.x.wrapping_sub(self.screen_origin.x),
            src.y.wrapping_sub(self.screen_origin.y),
        );
        let p = self.screen_rotation.rotate(diff);

        let mut g = GeoPoint::new(self.pixels_to_angle(p.x), self.pixels_to_angle(p.y));

        g.latitude = self.geo_location.latitude - g.latitude;

        // Plausibilitätsgrenze nahe der Pole (std::max/std::min mit genau der Auswahlregel der
        // C++-Standardbibliothek: max(a,b) = (a<b)?b:a, min(a,b) = (b<a)?b:a)
        let lo = Angle::degrees(-80.0);
        let hi = Angle::degrees(80.0);
        let m = if lo < g.latitude { g.latitude } else { lo };
        let latitude = if m < hi { m } else { hi };

        g.longitude = self.geo_location.longitude + g.longitude * latitude.invfastcosine();

        g
    }

    /// `GeoToScreen`
    pub fn geo_to_screen(&self, g: &GeoPoint) -> PixelPoint {
        let d = self.geo_location - *g;

        let p = self.screen_rotation.rotate(PixelPoint::new(
            (g.latitude.fastcosine() * self.angle_to_pixels(d.longitude)) as i32,
            self.angle_to_pixels(d.latitude) as i32,
        ));

        PixelPoint::new(
            self.screen_origin.x.wrapping_sub(p.x),
            self.screen_origin.y.wrapping_add(p.y),
        )
    }

    pub fn get_screen_origin(&self) -> &PixelPoint {
        &self.screen_origin
    }

    pub fn set_screen_origin_xy(&mut self, x: i32, y: i32) {
        self.screen_origin.x = x;
        self.screen_origin.y = y;
    }

    pub fn set_screen_origin(&mut self, pt: PixelPoint) {
        self.screen_origin = pt;
    }

    pub fn get_geo_location(&self) -> &GeoPoint {
        &self.geo_location
    }

    /// `SetGeoLocation`: übernimmt und normalisiert
    pub fn set_geo_location(&mut self, g: GeoPoint) {
        self.geo_location = g;
        self.geo_location.normalize();
    }

    /// `GeoToScreenDistance`: `uround(scale * x)`
    pub fn geo_to_screen_distance(&self, x: f64) -> u32 {
        uround(self.scale * x)
    }

    pub fn get_screen_angle(&self) -> Angle {
        self.screen_angle
    }

    pub fn set_screen_angle(&mut self, angle: Angle) {
        self.screen_angle = angle;
        self.screen_rotation = FastIntegerRotation::from_angle(angle);
    }

    pub fn get_screen_angle_rotation(&self, y: i32) -> FastRowRotation {
        FastRowRotation::new(self.screen_rotation, y)
    }
}
