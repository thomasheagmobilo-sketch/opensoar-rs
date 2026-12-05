// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::xy_data_store::{XYDataStore, Slot};
use crate::util::square;
use crate::angle::Angle;

#[derive(Clone, Copy, Debug)]
pub struct ErrorEllipse {
    pub x: f64,
    pub y: f64,
    pub halfmajor: f64,
    pub halfminor: f64,
    pub angle: Angle,
}

pub struct LeastSquares {
    store: XYDataStore,
    sum_xxw: f64,
    sum_xyw: f64,
    m: f64,
    b: f64,
    sum_error: f64,
    rms_error: f64,
    max_error: f64,
    y_ave: f64,
    x_mean: f64,
    y_mean: f64,
    x_s: f64,
    y_s: f64,
    xy_c: f64,
    x_var: f64,
    y_var: f64,
    xy_var: f64,
}

impl LeastSquares {
    #[allow(clippy::new_without_default)] // API 1:1 zu C++-Konstruktor
    pub fn new() -> Self {
        let mut ls = Self {
            store: XYDataStore::new(),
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
        };
        ls.reset();
        ls
    }

    pub fn reset(&mut self) {
        self.store.store_reset();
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

    pub fn compute(&mut self) {
        let denom = self.store.sum_weights * self.sum_xxw - self.store.sum_xw * self.store.sum_xw;
        if denom.abs() > 0.0 {
            self.m = (self.store.sum_weights * self.sum_xyw - self.store.sum_xw * self.store.sum_yw) / denom;
        } else {
            self.m = 0.0;
        }
        self.b = (self.store.sum_yw - self.m * self.store.sum_xw) / self.store.sum_weights;
        self.y_ave = self.store.sum_yw / self.store.sum_weights;

        let n = self.get_count();
        if n > 1 {
            let nf = n as f64;
            self.x_var = self.x_s / (nf - 1.0);
            self.y_var = self.y_s / (nf - 1.0);
            self.xy_var = self.xy_c / (nf - 1.0);
        }
    }

    pub fn update_y(&mut self, y: f64) {
        let x = (self.get_count() + 1) as f64;
        self.update(x, y, 1.0);
    }

    pub fn update(&mut self, x: f64, y: f64, weight: f64) {
        self.add(x, y, weight);
        self.compute();
        let error = (y - self.get_y_at(x)).abs();
        self.sum_error += square(error) * weight;
        if error > self.max_error {
            self.max_error = error;
        }
    }

    pub fn update_error(&mut self) {
        self.rms_error = (self.sum_error / self.store.sum_weights).sqrt();
    }

    pub fn add(&mut self, x: f64, y: f64, weight: f64) {
        self.store.store_add(x, y, weight);
        self.sum_xxw += square(x) * weight;
        self.sum_xyw += x * y * weight;

        let n = self.get_count();
        if n == 1 {
            self.x_mean = x;
            self.y_mean = y;
        } else {
            let nf = n as f64;
            let dx = x - self.x_mean;
            let dy = y - self.y_mean;
            self.x_mean += dx / nf;
            self.x_s += dx * (x - self.x_mean);
            self.y_mean += dy / nf;
            self.y_s += dy * (y - self.y_mean);
            self.xy_c += dx * (y - self.y_mean);
        }
    }

    pub fn remove(&mut self, i: usize) {
        assert!(i < self.get_count());
        let s = self.store.get_slots();
        let pt = s[i];
        let weight = pt.weight;
        self.sum_xxw -= square(pt.point.x) * weight;
        self.sum_xyw -= pt.point.x * pt.point.y * weight;
        self.store.store_remove(i);
        self.compute();
    }

    pub fn get_gradient(&self) -> f64 {
        assert!(!self.is_empty());
        self.m
    }

    pub fn get_average_y(&self) -> f64 {
        assert!(!self.is_empty());
        self.y_ave
    }

    pub fn get_y_at(&self, x: f64) -> f64 {
        assert!(!self.is_empty());
        x * self.m + self.b
    }

    pub fn get_y_at_min_x(&self) -> f64 {
        self.get_y_at(self.get_min_x())
    }

    pub fn get_y_at_max_x(&self) -> f64 {
        self.get_y_at(self.get_max_x())
    }

    pub fn get_mean_y(&self) -> f64 {
        assert!(!self.is_empty());
        self.y_mean
    }

    pub fn get_mean_x(&self) -> f64 {
        assert!(!self.is_empty());
        self.x_mean
    }

    pub fn get_var_x(&self) -> f64 {
        assert!(!self.is_empty());
        self.x_var
    }

    pub fn get_var_y(&self) -> f64 {
        assert!(!self.is_empty());
        self.y_var
    }

    pub fn get_cov_xy(&self) -> f64 {
        assert!(!self.is_empty());
        self.xy_var
    }

    pub fn is_empty(&self) -> bool {
        self.store.is_empty()
    }

    // --- von XYDataStore geerbte oeffentliche Methoden (LeastSquares : public XYDataStore,
    //     LeastSquares.hpp:76; XYDataStore.hpp:41-92) ---

    /// XYDataStore.hpp:45
    pub fn has_result(&self) -> bool {
        self.store.has_result()
    }

    /// XYDataStore.hpp:70
    pub fn get_middle_x(&self) -> f64 {
        self.store.get_middle_x()
    }

    /// XYDataStore.hpp:76
    pub fn get_min_y(&self) -> f64 {
        self.store.get_min_y()
    }

    /// XYDataStore.hpp:82
    pub fn get_max_y(&self) -> f64 {
        self.store.get_max_y()
    }

    /// XYDataStore.hpp:56 (public in C++): setzt NUR den Speicher zurueck, nicht die
    /// Regressionssummen (dafuer reset()).
    pub fn store_reset(&mut self) {
        self.store.store_reset();
    }

    pub fn get_count(&self) -> usize {
        self.store.get_count()
    }

    pub fn get_min_x(&self) -> f64 {
        self.store.get_min_x()
    }

    pub fn get_max_x(&self) -> f64 {
        self.store.get_max_x()
    }

    pub fn get_slots(&self) -> &[Slot] {
        self.store.get_slots()
    }

    pub fn get_error_ellipse(&self) -> ErrorEllipse {
        let a = self.get_var_x();
        let b = self.get_cov_xy();
        let c = b;
        let d = self.get_var_y();

        let t = a + d;
        let det = a * d - b * c;
        let la = t / 2.0;
        let lb = (t * t / 4.0 - det).sqrt();

        let l1 = la + lb;
        let l2 = la - lb;

        let (v1x, v2x) = if b == 0.0 {
            (1.0, 0.0)
        } else {
            (l1 - self.get_var_y(), l2 - self.get_var_y())
        };

        ErrorEllipse {
            angle: Angle::from_xy(v2x, v1x),
            halfmajor: l1.sqrt(),
            halfminor: l2.sqrt(),
            x: self.x_mean,
            y: self.y_mean,
        }
    }
}
