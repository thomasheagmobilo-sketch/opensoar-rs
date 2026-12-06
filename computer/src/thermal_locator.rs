// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Computer/ThermalLocator.{hpp,cpp}

use crate::state::ThermalLocatorInfo;
use crate::thermal_recency::{thermal_recency_fn, THERMALRECENCY_SIZE};
use basis_core::TimeStamp;
use geo_core::earth_math::find_latitude_longitude;
use geo_core::flat::flat_point::FlatPoint;
use geo_core::flat::flat_projection::FlatProjection;
use geo_core::{GeoPoint, SpeedVector};

pub const TLOCATOR_NMIN: usize = 5;
pub const TLOCATOR_NMAX: usize = THERMALRECENCY_SIZE;

#[derive(Clone, Copy, Debug)]
pub struct LocatorPoint {
    pub location: GeoPoint,
    pub loc_drift: FlatPoint,
    pub t_0: TimeStamp,
    pub w: f64,
    pub lift_weight: f64,
    pub recency_weight: f64,
}

impl LocatorPoint {
    fn zeroed() -> Self {
        Self {
            location: GeoPoint::zero(),
            loc_drift: FlatPoint::new(0.0, 0.0),
            t_0: TimeStamp::new(0.0),
            w: 0.0,
            lift_weight: 0.0,
            recency_weight: 0.0,
        }
    }

    fn drift(&mut self, t: TimeStamp, projection: &FlatProjection, wind_drift: &GeoPoint) {
        let dt = t - self.t_0;

        // thermal decay function is located in GenerateSineTables.cpp
        self.recency_weight = thermal_recency_fn(dt.abs() as u32);
        self.lift_weight = self.w * self.recency_weight;

        let p = self.location + *wind_drift * dt;

        // convert to flat earth coordinates
        self.loc_drift = projection.project_float(&p);
    }
}

pub struct ThermalLocator {
    pub points: [LocatorPoint; TLOCATOR_NMAX],
    pub n_index: usize,
    pub n_points: usize,
}

impl ThermalLocator {
    /// memset(0)
    pub fn zeroed() -> Self {
        Self { points: [LocatorPoint::zeroed(); TLOCATOR_NMAX], n_index: 0, n_points: 0 }
    }

    pub fn reset(&mut self) {
        self.n_index = 0;
        self.n_points = 0;
    }

    fn add_point(&mut self, t: TimeStamp, location: &GeoPoint, w: f64) {
        self.points[self.n_index].location = *location;
        self.points[self.n_index].t_0 = t;
        // std::max(w, -0.1) = (w < -0.1) ? -0.1 : w
        self.points[self.n_index].w = if w < -0.1 { -0.1 } else { w };
        // lift_weight and recency_weight are set by Drift()

        self.n_index = (self.n_index + 1) % self.points.len();

        if self.n_points < self.points.len() {
            self.n_points += 1;
        }
    }

    fn update(&mut self, t_0: TimeStamp, location_0: &GeoPoint, wind: SpeedVector, therm: &mut ThermalLocatorInfo) {
        if self.n_points < TLOCATOR_NMIN {
            therm.estimate_valid = false;
            return; // nothing to do.
        }

        let dloc = find_latitude_longitude(location_0, wind.bearing, wind.norm);

        let projection = FlatProjection::new(*location_0);

        // drift points
        self.drift(t_0, &projection, &(*location_0 - dloc));

        let av = self.glider_average();
        // find thermal center relative to glider's average position

        let mut f0 = FlatPoint::new(0.0, 0.0);
        let mut acc = 0.0_f64;
        for i in 0..self.n_points {
            let d = self.points[i].loc_drift - av;
            let lw = self.points[i].lift_weight;
            f0 += FlatPoint::new(d.x * lw, d.y * lw);
            acc += lw;
        }

        // if sufficient data, estimate location
        if acc <= 0.0 {
            therm.estimate_valid = false;
            return;
        }
        let s = 1.0 / acc;
        f0 = FlatPoint::new(f0.x * s, f0.y * s) + av;

        therm.estimate_location = projection.unproject_float(f0);
        therm.estimate_valid = true;
    }

    fn glider_average(&self) -> FlatPoint {
        let mut result = FlatPoint::new(0.0, 0.0);
        if self.n_points == 0 {
            return result;
        }

        // find glider's average position
        let mut acc = 0.0_f64;
        for i in 0..self.n_points {
            let rw = self.points[i].recency_weight;
            result += FlatPoint::new(self.points[i].loc_drift.x * rw, self.points[i].loc_drift.y * rw);
            acc += rw;
        }

        if acc > 0.0 {
            result.x /= acc;
            result.y /= acc;
        }

        result
    }

    fn drift(&mut self, t_0: TimeStamp, projection: &FlatProjection, traildrift: &GeoPoint) {
        for i in 0..self.n_points {
            self.points[i].drift(t_0, projection, traildrift);
        }
    }

    pub fn process(
        &mut self,
        circling: bool,
        time: TimeStamp,
        location: &GeoPoint,
        w: f64,
        wind: SpeedVector,
        therm: &mut ThermalLocatorInfo,
    ) {
        if circling {
            self.add_point(time, location, w);
            self.update(time, location, wind, therm);
        } else {
            self.reset();
        }
    }
}
