// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Math/LeastSquares.{hpp,cpp} und Math/XYDataStore.{hpp,cpp}, soweit der WaveComputer sie nutzt
//! (Reset, Update, Compute, Add, Getter). Nicht übersetzt (vom WaveComputer nicht benutzt):
//! Slot-Feld mit 1000 Plätzen, Remove/StoreRemove, GetErrorEllipse, UpdateError.

#[derive(Clone, Copy, Debug)]
pub struct LeastSquares {
    // XYDataStore
    pub sum_xw: f64,
    pub sum_yw: f64,
    pub sum_weights: f64,
    pub y_max: f64,
    pub y_min: f64,
    pub x_min: f64,
    pub x_max: f64,
    pub sum_n: u32,
    // LeastSquares
    pub sum_xxw: f64,
    pub sum_xyw: f64,
    pub m: f64,
    pub b: f64,
    pub sum_error: f64,
    pub rms_error: f64,
    pub max_error: f64,
    pub y_ave: f64,
    pub x_mean: f64,
    pub y_mean: f64,
    pub x_s: f64,
    pub y_s: f64,
    pub xy_c: f64,
    pub x_var: f64,
    pub y_var: f64,
    pub xy_var: f64,
}

impl LeastSquares {
    /// memset(0)
    pub const fn zeroed() -> Self {
        Self {
            sum_xw: 0.0,
            sum_yw: 0.0,
            sum_weights: 0.0,
            y_max: 0.0,
            y_min: 0.0,
            x_min: 0.0,
            x_max: 0.0,
            sum_n: 0,
            sum_xxw: 0.0,
            sum_xyw: 0.0,
            m: 0.0,
            b: 0.0,
            sum_error: 0.0,
            rms_error: 0.0,
            max_error: 0.0,
            y_ave: 0.0,
            x_mean: 0.0,
            y_mean: 0.0,
            x_s: 0.0,
            y_s: 0.0,
            xy_c: 0.0,
            x_var: 0.0,
            y_var: 0.0,
            xy_var: 0.0,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.sum_n == 0
    }

    pub fn has_result(&self) -> bool {
        self.sum_n >= 2
    }

    pub fn get_count(&self) -> u32 {
        self.sum_n
    }

    pub fn get_min_x(&self) -> f64 {
        self.x_min
    }

    pub fn get_max_x(&self) -> f64 {
        self.x_max
    }

    pub fn get_middle_x(&self) -> f64 {
        (self.x_min + self.x_max) / 2.0
    }

    pub fn get_average_y(&self) -> f64 {
        self.y_ave
    }

    pub fn get_y_at(&self, x: f64) -> f64 {
        x * self.m + self.b
    }

    pub fn get_y_at_min_x(&self) -> f64 {
        self.get_y_at(self.get_min_x())
    }

    pub fn get_y_at_max_x(&self) -> f64 {
        self.get_y_at(self.get_max_x())
    }

    fn store_reset(&mut self) {
        self.sum_n = 0;
        self.sum_xw = 0.0;
        self.sum_yw = 0.0;
        self.sum_weights = 0.0;
    }

    fn store_add(&mut self, x: f64, y: f64, weight: f64) {
        // Update maximum/minimum values
        if self.is_empty() || y > self.y_max {
            self.y_max = y;
        }
        if self.is_empty() || y < self.y_min {
            self.y_min = y;
        }
        if self.is_empty() || x > self.x_max {
            self.x_max = x;
        }
        if self.is_empty() || x < self.x_min {
            self.x_min = x;
        }

        self.sum_n += 1;

        // Add weighted point
        self.sum_weights += weight;
        self.sum_xw += x * weight;
        self.sum_yw += y * weight;
    }

    pub fn reset(&mut self) {
        self.store_reset();
        self.sum_xxw = 0.0;
        self.sum_xyw = 0.0;
        self.max_error = 0.0;
        self.sum_error = 0.0;
        self.rms_error = 0.0;
        self.x_mean = 0.0;
        self.y_mean = 0.0;
        self.x_s = 0.0;
        self.y_s = 0.0;
        self.xy_c = 0.0;
        self.x_var = 0.0;
        self.y_var = 0.0;
        self.xy_var = 0.0;
    }

    fn compute(&mut self) {
        let denom = self.sum_weights * self.sum_xxw - self.sum_xw * self.sum_xw;
        if denom.abs() > 0.0 {
            self.m = (self.sum_weights * self.sum_xyw - self.sum_xw * self.sum_yw) / denom;
        } else {
            self.m = 0.0;
        }

        self.b = (self.sum_yw - self.m * self.sum_xw) / self.sum_weights;
        self.y_ave = self.sum_yw / self.sum_weights;

        let n = self.get_count();
        if n > 1 {
            let d = (n - 1) as f64;
            self.x_var = self.x_s / d;
            self.y_var = self.y_s / d;
            self.xy_var = self.xy_c / d;
        }
    }

    pub fn update(&mut self, x: f64, y: f64, weight: f64) {
        // Add new point
        self.add(x, y, weight);

        // Update calculation
        self.compute();

        // Calculate error
        let error = (y - self.get_y_at(x)).abs();
        self.sum_error += (error * error) * weight;
        if error > self.max_error {
            self.max_error = error;
        }
    }

    fn add(&mut self, x: f64, y: f64, weight: f64) {
        self.store_add(x, y, weight);

        self.sum_xxw += (x * x) * weight;
        self.sum_xyw += x * y * weight;

        // See Knuth TAOCP vol 2, 3rd edition, page 232
        let n = self.get_count();
        if n == 1 {
            self.x_mean = x;
            self.y_mean = y;
        } else {
            let dx = x - self.x_mean;
            let dy = y - self.y_mean;
            self.x_mean += dx / n as f64;
            self.x_s += dx * (x - self.x_mean);
            self.y_mean += dy / n as f64;
            self.y_s += dy * (y - self.y_mean);
            self.xy_c += dx * (y - self.y_mean);
        }
    }
}
