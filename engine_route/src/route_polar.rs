// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

// Engine/Route/RoutePolar.hpp/.cpp
use engine_glide::{GlidePolar, GlideResult, GlideSettings, GlideState, MacCready};
use geo_core::flat::FlatGeoPoint;
use geo_core::{GeoVector, SpeedVector};
use math_core::Angle;

pub const ROUTEPOLAR_Q0: u32 = 6;
pub const ROUTEPOLAR_Q1: u32 = 2 * ROUTEPOLAR_Q0 - 1;
pub const ROUTEPOLAR_Q2: u32 = 4 * ROUTEPOLAR_Q0;
pub const ROUTEPOLAR_Q3: u32 = 8 * ROUTEPOLAR_Q0;
pub const ROUTEPOLAR_POINTS: u32 = ROUTEPOLAR_Q3 + 1;

#[derive(Clone, Copy, Debug, Default)]
pub struct RoutePolarPoint {
    pub slowness: f64,
    pub gradient: f64,
    pub inv_gradient: f64,
    pub valid: bool,
}

impl RoutePolarPoint {
    pub fn new(slowness: f64, gradient: f64) -> Self {
        let inv_gradient = if gradient > 0.0 { 1.0 / gradient } else { 0.0 };
        Self { slowness, gradient, inv_gradient, valid: true }
    }
}

#[derive(Clone, Debug)]
pub struct RoutePolar {
    points: [RoutePolarPoint; ROUTEPOLAR_POINTS as usize],
}

impl Default for RoutePolar {
    // C++: RoutePolars wird wertinitialisiert (Nullen), siehe Treiber.
    fn default() -> Self {
        Self { points: [RoutePolarPoint::default(); ROUTEPOLAR_POINTS as usize] }
    }
}

const INDEX_TO_POINT: [(i32, i32); 49] = [
    (128, 0), (126, 16), (123, 32), (118, 48), (111, 62), (102, 76), (91, 89), (79, 100),
    (66, 109), (51, 117), (36, 122), (20, 126), (4, 127), (-12, 127), (-28, 124), (-44, 120),
    (-59, 113), (-73, 104), (-86, 94), (-97, 82), (-107, 69), (-115, 55), (-121, 40), (-125, 24),
    (-127, 8), (-127, -8), (-125, -24), (-121, -40), (-115, -55), (-107, -69), (-97, -82),
    (-86, -94), (-73, -104), (-59, -113), (-44, -120), (-28, -124), (-12, -127), (4, -127),
    (20, -126), (36, -122), (51, -117), (66, -109), (79, -100), (91, -89), (102, -76),
    (111, -62), (118, -48), (123, -32), (126, -16),
];

impl RoutePolar {
    fn solve_task(
        settings: &GlideSettings,
        glide_polar: &GlidePolar,
        wind: &SpeedVector,
        theta: Angle,
        glide: bool,
    ) -> GlideResult {
        let mac_cready = MacCready::new_with_settings(settings, glide_polar);
        let task = GlideState::new(GeoVector::new(1.0, theta), 0.0, 0.0, *wind);
        if glide { mac_cready.solve_straight(&task) } else { mac_cready.solve(&task) }
    }

    pub fn initialise(&mut self, settings: &GlideSettings, polar: &GlidePolar, wind: &SpeedVector, is_glide: bool) {
        let ang_step = Angle::full_circle() / (ROUTEPOLAR_POINTS as f64);
        let mut ang = Angle::quarter_circle();
        for i in 0..ROUTEPOLAR_POINTS as usize {
            let res = Self::solve_task(settings, polar, wind, ang, is_glide);
            if res.is_ok() {
                self.points[i] = RoutePolarPoint::new(res.time_elapsed, res.height_glide);
            } else {
                self.points[i].valid = false;
            }
            ang -= ang_step;
        }
    }

    pub fn get_point(&self, index: usize) -> &RoutePolarPoint {
        &self.points[index]
    }

    pub fn index_to_dxdy(index: i32) -> FlatGeoPoint {
        let (x, y) = INDEX_TO_POINT[index as usize];
        FlatGeoPoint::new(x, y)
    }
}
