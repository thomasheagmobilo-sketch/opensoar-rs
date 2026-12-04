// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::kalman_filter_1d::KalmanFilter1d;
use std::time::{Duration, Instant};

pub struct SelfTimingKalmanFilter1d {
    filter_: KalmanFilter1d,
    max_dt: Duration,
    /// Zeitstempel-Variante (update_at): letzter Zeitpunkt in ns seit Uhr-Epoche;
    /// wie C++ `TimePoint last_update_time` mit Epoche 0 vorbelegt.
    last_update_ns: i128,
}

impl SelfTimingKalmanFilter1d {
    pub fn new(max_dt: Duration, var_x_accel: f64) -> Self {
        Self {
            filter_: KalmanFilter1d::new(var_x_accel),
            max_dt,
            last_update_ns: 0,
        }
    }

    /// SelfTimingKalmanFilter1d.cpp `Update()` mit echter Uhr. Das Original zaehlt ab der
    /// Epoche der steady_clock (Android: CLOCK_MONOTONIC seit Boot); `last_update_time` ist
    /// anfangs 0, der erste dt ist also die Uhrzeit selbst (nicht "unendlich"). std kennt
    /// keine Boot-Epoche: hier wird ab dem ersten Aufruf im Prozess gezaehlt (Abweichung nur
    /// im Vergleich des allerersten dt mit max_dt, wenn max_dt zwischen Prozess- und Bootzeit liegt).
    pub fn update(&mut self, z_abs: f64, var_z_abs: f64) {
        static EPOCH: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
        let epoch = *EPOCH.get_or_init(Instant::now);
        let now_ns = epoch.elapsed().as_nanos() as i128;
        self.update_at(z_abs, var_z_abs, now_ns);
    }

    /// Zeitstempel-Variante von SelfTimingKalmanFilter1d.cpp `Update()`: statt
    /// `Clock::now()` wird `now_ns` (Nanosekunden seit Uhr-Epoche, steady_clock unter
    /// libc++/bionic/glibc = ns) uebergeben. Rechnung wie das Original:
    /// dt = max(now - last, 1us); last = now; dt > max_dt -> Reset();
    /// Update(z, var, ToFloatSeconds(dt)) mit ToFloatSeconds = ns / 1e9 (duration_cast auf double).
    pub fn update_at(&mut self, z_abs: f64, var_z_abs: f64, now_ns: i128) {
        let dt_ns = (now_ns - self.last_update_ns).max(1000);
        self.last_update_ns = now_ns;
        if dt_ns > self.max_dt.as_nanos() as i128 {
            self.filter_.reset(0.0, 0.0);
        }
        self.filter_.update(z_abs, var_z_abs, dt_ns as f64 / 1.0e9);
    }

    pub fn update_with_dt(&mut self, z_abs: f64, var_z_abs: f64, dt: f64) {
        if dt > self.max_dt.as_secs_f64() {
            self.filter_.reset(0.0, 0.0);
        }
        self.filter_.update(z_abs, var_z_abs, dt);
    }

    pub fn reset(&mut self, x_abs_value: f64, x_vel_value: f64) {
        self.filter_.reset(x_abs_value, x_vel_value);
    }

    pub fn set_acceleration_variance(&mut self, var_x_accel: f64) {
        self.filter_.set_acceleration_variance(var_x_accel);
    }

    pub fn get_x_abs(&self) -> f64 { self.filter_.get_x_abs() }
    pub fn get_x_vel(&self) -> f64 { self.filter_.get_x_vel() }
    pub fn get_cov_abs_abs(&self) -> f64 { self.filter_.get_cov_abs_abs() }
    pub fn get_cov_abs_vel(&self) -> f64 { self.filter_.get_cov_abs_vel() }
    pub fn get_cov_vel_vel(&self) -> f64 { self.filter_.get_cov_vel_vel() }
}
