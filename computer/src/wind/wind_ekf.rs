// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Computer/Wind/WindEKF.{hpp,cpp} (rechnet bewusst in float)

use math_core::FloatPoint2D;

const WIND_K0: f32 = 1.0e-2f32;
const WIND_K1: f32 = 1.0e-5f32;

#[derive(Clone, Copy, Debug)]
pub struct WindEkf {
    pub x: [f32; 3],
    pub k: f32,
}

impl WindEkf {
    /// memset(0)
    pub fn zeroed() -> Self {
        Self { x: [0.0; 3], k: 0.0 }
    }

    pub fn update(&mut self, airspeed: f32, gps_vel: FloatPoint2D) {
        // airsp = sf * | gps_v - wind_v |
        let dx: f32 = gps_vel.x - self.x[0];
        let dy: f32 = gps_vel.y - self.x[1];
        let mag: f32 = dx.hypot(dy);

        let kk: [f32; 3] = [
            -self.x[2] * dx / mag * self.k,
            -self.x[2] * dy / mag * self.k,
            mag * WIND_K1,
        ];

        self.k += 0.01f32 * (WIND_K0 - self.k);

        // measurement equation
        let error: f32 = airspeed - self.x[2] * mag;
        self.x[0] += kk[0] * error;
        self.x[1] += kk[1] * error;
        self.x[2] += kk[2] * error;

        // limit values
        self.x[2] = self.x[2].clamp(0.5f32, 1.5f32);
    }

    pub fn init(&mut self) {
        self.k = WIND_K0 * 4.0f32;
        self.x[0] = 0.0;
        self.x[1] = 0.0; // initial wind speed (m/s)
        self.x[2] = 1.0; // initial scale factor
    }

    pub fn get_result(&self) -> FloatPoint2D {
        FloatPoint2D { x: self.x[0], y: self.x[1] }
    }
}
