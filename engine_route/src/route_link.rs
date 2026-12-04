// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

// Engine/Route/RouteLink.hpp/.cpp, Point.hpp
use crate::route_polar::ROUTEPOLAR_POINTS;
use geo_core::flat::{AFlatGeoPoint, FlatGeoPoint, FlatProjection};
use math_core::{uround, Angle};

pub type RoutePoint = AFlatGeoPoint;

fn angle_to_index(a: Angle) -> u32 {
    let i = (ROUTEPOLAR_POINTS as f64) * (1.25 - a.as_bearing() / Angle::full_circle());
    uround(i) % ROUTEPOLAR_POINTS
}

fn xy_to_index(x: f64, y: f64) -> u32 {
    angle_to_index(Angle::from_xy(y, x))
}

/// RouteLinkBase; operator== vergleicht (wie C++ default) first und second MIT Höhe.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct RouteLinkBase {
    pub first: RoutePoint,
    pub second: RoutePoint,
}

impl RouteLinkBase {
    pub const fn new(dest: RoutePoint, origin: RoutePoint) -> Self {
        Self { first: dest, second: origin }
    }

    pub fn distance(&self) -> u32 {
        self.first.point.distance(&self.second.point)
    }

    pub fn is_short(&self) -> bool {
        const MIN_STEP: u32 = 3;
        let delta = self.get_delta();
        (delta.x.wrapping_abs() as u32) < MIN_STEP && (delta.y.wrapping_abs() as u32) < MIN_STEP
    }

    pub fn dot_product(&self, o: &RouteLinkBase) -> i32 {
        o.get_delta().dot_product(self.get_delta())
    }

    pub fn cross_product(&self, o: &RouteLinkBase) -> i32 {
        o.get_delta().cross_product(self.get_delta())
    }

    fn get_delta(&self) -> FlatGeoPoint {
        self.second.point - self.first.point
    }
}

#[derive(Clone, Copy, Debug)]
pub struct RouteLink {
    pub base: RouteLinkBase,
    pub d: f64,
    pub inv_d: f64,
    pub polar_index: u32,
}

impl RouteLink {
    pub fn from_base(link: &RouteLinkBase, proj: &FlatProjection) -> Self {
        let mut l = Self { base: *link, d: 0.0, inv_d: 0.0, polar_index: 0 };
        l.calc_speedups(proj);
        l
    }

    pub fn new(first: RoutePoint, second: RoutePoint, proj: &FlatProjection) -> Self {
        Self::from_base(&RouteLinkBase::new(first, second), proj)
    }

    pub fn first(&self) -> RoutePoint { self.base.first }
    pub fn second(&self) -> RoutePoint { self.base.second }

    fn calc_speedups(&mut self, proj: &FlatProjection) {
        let scale = proj.get_approximate_scale();
        let dx = self.base.first.point.x.wrapping_sub(self.base.second.point.x);
        let dy = self.base.first.point.y.wrapping_sub(self.base.second.point.y);
        if dx == 0 && dy == 0 {
            self.d = 0.0;
            self.inv_d = 0.0;
            self.polar_index = 0;
            return;
        }
        self.polar_index = xy_to_index(dx as f64, dy as f64);
        self.d = (dx as f64).hypot(dy as f64) * scale;
        self.inv_d = 1.0 / self.d;
    }
}
