// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::least_squares::LeastSquares;

pub struct ConvexFilter {
    ls: LeastSquares,
}

impl ConvexFilter {
    #[allow(clippy::new_without_default)] // API 1:1 zu C++-Konstruktor
    pub fn new() -> Self {
        Self { ls: LeastSquares::new() }
    }

    pub fn reset(&mut self) {
        self.ls.reset();
    }

    pub fn update_convex_positive(&mut self, x: f64, y: f64) {
        self.update_convex(x, y, 1);
    }

    pub fn update_convex_negative(&mut self, x: f64, y: f64) {
        self.update_convex(x, y, -1);
    }

    pub fn get_last_y(&self) -> f64 {
        assert!(!self.ls.is_empty());
        let slots = self.ls.get_slots();
        slots[self.ls.get_count() - 1].point.y
    }

    fn update_convex(&mut self, x: f64, y: f64, csign: i32) {
        if !self.ls.is_empty() && x <= self.ls.get_max_x() {
            return;
        }
        self.ls.update(x, y, 1.0);

        while self.ls.get_count() > 2 {
            let n = self.ls.get_count();
            let s = self.ls.get_slots();
            let next = s[n - 1].point;
            let prev = s[n - 3].point;
            let m = (next.y - prev.y) / (next.x - prev.x);
            let cur = s[n - 2].point;
            let y_est = (cur.x - prev.x) * m + prev.y;

            if (csign as f64) * (cur.y - y_est) > 0.0 {
                return;
            }
            self.ls.remove(n - 2);
        }
    }

    pub fn is_empty(&self) -> bool {
        self.ls.is_empty()
    }

    // --- von LeastSquares (public Basisklasse, ConvexFilter.hpp:16) geerbte Methoden ---

    /// LeastSquares.hpp:97
    pub fn get_gradient(&self) -> f64 { self.ls.get_gradient() }
    /// LeastSquares.hpp:103
    pub fn get_average_y(&self) -> f64 { self.ls.get_average_y() }
    /// LeastSquares.hpp:109
    pub fn get_y_at(&self, x: f64) -> f64 { self.ls.get_y_at(x) }
    /// LeastSquares.hpp:115
    pub fn get_y_at_min_x(&self) -> f64 { self.ls.get_y_at_min_x() }
    /// LeastSquares.hpp:119
    pub fn get_y_at_max_x(&self) -> f64 { self.ls.get_y_at_max_x() }
    /// LeastSquares.hpp:123
    pub fn get_mean_y(&self) -> f64 { self.ls.get_mean_y() }
    /// LeastSquares.hpp:129
    pub fn get_mean_x(&self) -> f64 { self.ls.get_mean_x() }
    /// LeastSquares.hpp:135
    pub fn get_var_x(&self) -> f64 { self.ls.get_var_x() }
    /// LeastSquares.hpp:141
    pub fn get_var_y(&self) -> f64 { self.ls.get_var_y() }
    /// LeastSquares.hpp:147
    pub fn get_cov_xy(&self) -> f64 { self.ls.get_cov_xy() }
    /// LeastSquares.hpp:159 (public)
    pub fn update_y(&mut self, y: f64) { self.ls.update_y(y); }
    /// LeastSquares.hpp:169 (public)
    pub fn update(&mut self, x: f64, y: f64, weight: f64) { self.ls.update(x, y, weight); }
    /// LeastSquares.hpp:174
    pub fn get_error_ellipse(&self) -> crate::least_squares::ErrorEllipse { self.ls.get_error_ellipse() }
    /// XYDataStore.hpp:45
    pub fn has_result(&self) -> bool { self.ls.has_result() }
    /// XYDataStore.hpp:58
    pub fn get_min_x(&self) -> f64 { self.ls.get_min_x() }
    /// XYDataStore.hpp:64
    pub fn get_max_x(&self) -> f64 { self.ls.get_max_x() }
    /// XYDataStore.hpp:70
    pub fn get_middle_x(&self) -> f64 { self.ls.get_middle_x() }
    /// XYDataStore.hpp:76
    pub fn get_min_y(&self) -> f64 { self.ls.get_min_y() }
    /// XYDataStore.hpp:82
    pub fn get_max_y(&self) -> f64 { self.ls.get_max_y() }
    /// XYDataStore.hpp:56
    pub fn store_reset(&mut self) { self.ls.store_reset(); }

    pub fn get_count(&self) -> usize {
        self.ls.get_count()
    }

    pub fn get_slots(&self) -> &[crate::xy_data_store::Slot] {
        self.ls.get_slots()
    }
}
