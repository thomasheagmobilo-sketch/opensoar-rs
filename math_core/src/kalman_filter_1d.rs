// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::util::square;

pub struct KalmanFilter1d {
    x_abs_: f64,
    x_vel_: f64,
    p_abs_abs_: f64,
    p_abs_vel_: f64,
    p_vel_vel_: f64,
    var_x_accel_: f64,
}

impl KalmanFilter1d {
    pub fn new(var_x_accel: f64) -> Self {
        let mut kf = Self {
            x_abs_: 0.0,
            x_vel_: 0.0,
            p_abs_abs_: 0.0,
            p_abs_vel_: 0.0,
            p_vel_vel_: 0.0,
            var_x_accel_: var_x_accel,
        };
        kf.reset(0.0, 0.0);
        kf
    }

    pub fn reset(&mut self, x_abs_value: f64, x_vel_value: f64) {
        self.x_abs_ = x_abs_value;
        self.x_vel_ = x_vel_value;
        self.p_abs_abs_ = 1.0e6;
        self.p_abs_vel_ = 0.0;
        self.p_vel_vel_ = self.var_x_accel_;
    }

    pub fn set_acceleration_variance(&mut self, var_x_accel: f64) {
        self.var_x_accel_ = var_x_accel;
    }

    pub fn update(&mut self, z_abs: f64, var_z_abs: f64, dt: f64) {
        const F1: f64 = 1.0;
        // Original: assert(dt > 0) - im Release (NDEBUG, Android) ohne Wirkung; dt <= 0 und NaN rechnen einfach weiter.

        self.x_abs_ += self.x_vel_ * dt;
        let dt2 = square(dt);
        let dt3 = dt * dt2;
        let dt4 = square(dt2);

        self.p_abs_abs_ += 2.0 * dt * self.p_abs_vel_ + dt2 * self.p_vel_vel_ + self.var_x_accel_ * dt4 / 4.0;
        self.p_abs_vel_ += dt * self.p_vel_vel_ + self.var_x_accel_ * dt3 / 2.0;
        self.p_vel_vel_ += self.var_x_accel_ * dt2;

        let y = z_abs - self.x_abs_;
        let s_inv = F1 / (self.p_abs_abs_ + var_z_abs);
        let k_abs = self.p_abs_abs_ * s_inv;
        let k_vel = self.p_abs_vel_ * s_inv;

        self.x_abs_ += k_abs * y;
        self.x_vel_ += k_vel * y;

        self.p_vel_vel_ -= self.p_abs_vel_ * k_vel;
        self.p_abs_vel_ -= self.p_abs_vel_ * k_abs;
        self.p_abs_abs_ -= self.p_abs_abs_ * k_abs;
    }

    pub fn get_x_abs(&self) -> f64 { self.x_abs_ }
    pub fn get_x_vel(&self) -> f64 { self.x_vel_ }
    pub fn get_cov_abs_abs(&self) -> f64 { self.p_abs_abs_ }
    pub fn get_cov_abs_vel(&self) -> f64 { self.p_abs_vel_ }
    pub fn get_cov_vel_vel(&self) -> f64 { self.p_vel_vel_ }
}
