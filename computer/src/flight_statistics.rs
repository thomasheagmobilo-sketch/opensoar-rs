// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! FlightStatistics.{hpp,cpp}. Der Mutex entfällt (ein Thread, &mut self).

use math_core::{ConvexFilter, Histogram, LeastSquares};

/// std::max(a, b) = (a < b) ? b : a
fn cmax(a: f64, b: f64) -> f64 {
    if a < b { b } else { a }
}

/// std::min(a, b) = (b < a) ? b : a
fn cmin(a: f64, b: f64) -> f64 {
    if b < a { b } else { a }
}

/// duration_cast<duration<double, hours::period>>
fn to_hours(t: f64) -> f64 {
    t / 3600.0
}

fn to_normalised_hours(t: f64) -> f64 {
    if t > 0.0 { to_hours(t) } else { 0.0 }
}

const PERCENTILE_VARIO: f64 = 0.1;

pub struct FlightStatistics {
    pub thermal_average: LeastSquares,
    pub altitude: LeastSquares,
    pub altitude_base: ConvexFilter,
    pub altitude_ceiling: ConvexFilter,
    pub task_speed: LeastSquares,
    pub altitude_terrain: LeastSquares,
    pub vario_circling_histogram: Histogram,
    pub vario_cruise_histogram: Histogram,
}

impl FlightStatistics {
    /// Entspricht dem nullinitialisierten C++-Objekt (vor Reset()).
    pub fn zeroed() -> Self {
        Self {
            thermal_average: LeastSquares::new(),
            altitude: LeastSquares::new(),
            altitude_base: ConvexFilter::new(),
            altitude_ceiling: ConvexFilter::new(),
            task_speed: LeastSquares::new(),
            altitude_terrain: LeastSquares::new(),
            vario_circling_histogram: Histogram::new(),
            vario_cruise_histogram: Histogram::new(),
        }
    }

    pub fn reset(&mut self) {
        self.thermal_average.reset();
        self.altitude.reset();
        self.altitude_base.reset();
        self.altitude_ceiling.reset();
        self.task_speed.reset();
        self.altitude_terrain.reset();
        self.vario_circling_histogram.reset(-7.5, 7.5);
        self.vario_cruise_histogram.reset(-7.5, 7.5);
    }

    pub fn start_task(&mut self) {
        // JMW clear thermal climb average on task start
        //  thermal_average.Reset();
        self.vario_circling_histogram.clear();
        self.vario_cruise_histogram.clear();
    }

    pub fn add_altitude_terrain(&mut self, tflight: f64, terrainalt: f64) {
        self.altitude_terrain.update(to_normalised_hours(tflight), terrainalt, 1.0);
    }

    pub fn add_altitude(&mut self, tflight: f64, alt: f64, final_glide: bool) {
        let t = to_normalised_hours(tflight);

        self.altitude.update(t, alt, 1.0);

        // update working ceiling immediately if above
        if !self.altitude_ceiling.is_empty() && (alt > self.altitude_ceiling.get_last_y()) {
            self.altitude_ceiling.update_convex_positive(t, alt);
        }

        // update working base immediately if below and not in final glide
        if !self.altitude_base.is_empty() && (alt < self.altitude_base.get_last_y()) && !final_glide {
            self.altitude_base.update_convex_negative(t, alt);
        }
    }

    pub fn average_thermal_adjusted(&self, mc_current: f64, circling: bool) -> f64 {
        let mc_stats;

        if !self.thermal_average.is_empty() && (self.thermal_average.get_average_y() > 0.0) {
            if mc_current > 0.0 && circling {
                mc_stats = ((self.thermal_average.get_count() as f64) * self.thermal_average.get_average_y()
                    + mc_current)
                    / ((self.thermal_average.get_count() + 1) as f64);
            } else {
                mc_stats = self.thermal_average.get_average_y();
            }
        } else {
            mc_stats = mc_current;
        }

        mc_stats
    }

    pub fn add_task_speed(&mut self, tflight: f64, val: f64) {
        self.task_speed.update(to_hours(tflight), val, 1.0);
    }

    pub fn add_climb_base(&mut self, tflight: f64, alt: f64) {
        // only add base after finished second climb, to avoid having the takeoff height
        // as the base
        if self.altitude_ceiling.has_result() {
            self.altitude_base.update_convex_negative(to_normalised_hours(tflight), alt);
        }
    }

    pub fn add_climb_ceiling(&mut self, tflight: f64, alt: f64) {
        self.altitude_ceiling.update_convex_positive(to_normalised_hours(tflight), alt);
    }

    /// Adds a thermal to the ThermalAverage calculator; v = average climb speed of the last thermal
    pub fn add_thermal_average(&mut self, tflight_start: f64, tflight_end: f64, v: f64) {
        self.thermal_average.update(to_normalised_hours(tflight_start), v, to_hours(tflight_end - tflight_start));
    }

    pub fn add_climb_rate(&mut self, _tflight: f64, vario: f64, circling: bool) {
        if circling {
            self.vario_circling_histogram.update_histogram(vario);
        } else {
            self.vario_cruise_histogram.update_histogram(vario);
        }
    }

    pub fn get_min_working_height(&self) -> f64 {
        if self.altitude_base.is_empty() {
            return 0.0;
        }

        // working height is average base less one standard deviation, or
        // the minimum encountered if this is higher
        cmax(self.altitude_base.get_min_y(), self.altitude_base.get_average_y() - self.altitude_base.get_var_y().sqrt())
    }

    pub fn get_max_working_height(&self) -> f64 {
        if self.altitude_ceiling.is_empty() {
            return 0.0;
        }

        // working height is average ceiling plus one standard deviation, or
        // the maximum encountered if this is lower
        let mut result = cmin(
            self.altitude_ceiling.get_max_y(),
            self.altitude_ceiling.get_average_y() + self.altitude_ceiling.get_var_y().sqrt(),
        );
        if !self.altitude.is_empty() {
            result = cmax(self.altitude.get_max_y(), result);
        }
        result
    }

    pub fn get_vario_scale_positive(&self) -> f64 {
        cmax(
            self.vario_circling_histogram.get_percentile(1.0 - PERCENTILE_VARIO),
            self.vario_cruise_histogram.get_percentile(1.0 - PERCENTILE_VARIO),
        )
    }

    pub fn get_vario_scale_negative(&self) -> f64 {
        cmin(
            self.vario_circling_histogram.get_percentile(PERCENTILE_VARIO),
            self.vario_cruise_histogram.get_percentile(PERCENTILE_VARIO),
        )
    }
}
