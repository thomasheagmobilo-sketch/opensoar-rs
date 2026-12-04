// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Engine/Airspace/AirspaceAircraftPerformance.hpp + .cpp

use engine_glide::{AircraftStateFilter, FloatDuration, GlidePolar, GlideResult};
use math_core::zero_finder::ZeroFinder;

const BIG: FloatDuration = 1000000.0;

/// C++ std::max(a, b): liefert b nur, wenn a < b.
fn std_max(a: f64, b: f64) -> f64 {
    if a < b { b } else { a }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AirspaceAircraftPerformance {
    pub vertical_tolerance: f64,
    pub cruise_speed: f64,
    pub cruise_descent: f64,
    pub descent_rate: f64,
    pub climb_rate: f64,
    pub max_speed: f64,
}

impl AirspaceAircraftPerformance {
    /// Konstruktor mit Simple-Tag
    pub const fn simple() -> Self {
        Self {
            vertical_tolerance: 0.0,
            cruise_speed: 30.0,
            cruise_descent: 2.0,
            descent_rate: 2.0,
            climb_rate: 10.0,
            max_speed: 30.0,
        }
    }

    pub fn from_polar(polar: &GlidePolar) -> Self {
        Self {
            vertical_tolerance: 0.0,
            cruise_speed: polar.get_v_best_ld(),
            cruise_descent: polar.get_s_best_ld(),
            descent_rate: polar.get_s_max(),
            climb_rate: polar.get_mc(),
            max_speed: polar.get_v_max(),
        }
    }

    pub fn from_filter(filter: &AircraftStateFilter) -> Self {
        Self {
            vertical_tolerance: 0.01,
            cruise_speed: filter.get_speed(),
            cruise_descent: -filter.get_climb_rate(),
            descent_rate: -filter.get_climb_rate(),
            climb_rate: filter.get_climb_rate(),
            max_speed: filter.get_speed(),
        }
    }

    pub fn from_polar_solution(polar: &GlidePolar, solution: &GlideResult) -> Self {
        let cruise_speed = if solution.time_elapsed > 0.0 {
            solution.vector.distance / solution.time_elapsed
        } else {
            1.0
        };
        let cruise_descent = if solution.time_elapsed > 0.0 {
            (if solution.height_climb > 0.0 { -solution.height_climb } else { solution.height_glide })
                / solution.time_elapsed
        } else {
            0.0
        };
        let climb_rate = if solution.time_elapsed > 0.0 && solution.height_climb > 0.0 { polar.get_mc() } else { 0.0 };
        Self {
            vertical_tolerance: 0.001,
            cruise_speed,
            cruise_descent,
            descent_rate: polar.get_s_best_ld(),
            climb_rate,
            max_speed: cruise_speed,
        }
    }

    pub fn get_cruise_speed(&self) -> f64 {
        self.cruise_speed
    }
    pub fn get_cruise_descent(&self) -> f64 {
        self.cruise_descent
    }
    pub fn get_descent_rate(&self) -> f64 {
        self.descent_rate
    }
    pub fn get_climb_rate(&self) -> f64 {
        self.climb_rate
    }
    pub fn get_max_speed(&self) -> f64 {
        self.max_speed
    }

    pub fn solution_general(&self, distance: f64, dh: f64) -> FloatDuration {
        let t_cruise: FloatDuration = if distance > 0.0 { distance / self.get_cruise_speed() } else { 0.0 };
        let h_descent = dh - t_cruise * self.get_cruise_descent();
        if h_descent.abs() < 1.0 {
            return t_cruise;
        }
        if h_descent > 0.0 {
            let mod_descent_rate = self.get_descent_rate() + self.vertical_tolerance;
            if mod_descent_rate <= 0.0 {
                return BIG;
            }
            let t_descent = h_descent / mod_descent_rate;
            return std_max(t_cruise, t_descent);
        }
        let mod_climb_rate = self.get_climb_rate() + self.vertical_tolerance;
        if mod_climb_rate <= 0.0 {
            return BIG;
        }
        let t_climb = -h_descent / mod_climb_rate;
        t_cruise + t_climb
    }

    pub fn solution_vertical(
        &self,
        distance: f64,
        altitude: f64,
        base: f64,
        top: f64,
        intercept_alt: &mut f64,
    ) -> FloatDuration {
        if !self.solution_exists(distance, altitude, base, top) {
            return -1.0;
        }
        if top <= base {
            let t_this = self.solution_general(distance, altitude - top);
            if t_this < BIG {
                *intercept_alt = top;
                return t_this;
            }
            return -1.0;
        }
        let mut aaiv = InterceptVertical {
            perf: self,
            distance,
            alt: altitude,
            h_min: base,
            xmin: base,
            xmax: top,
        };
        aaiv.solve(intercept_alt)
    }

    pub fn solution_horizontal(
        &self,
        distance_min: f64,
        distance_max: f64,
        altitude: f64,
        h: f64,
        intercept_distance: &mut f64,
    ) -> FloatDuration {
        if !self.solution_exists(distance_max, altitude, h, h) {
            return -1.0;
        }
        let dh = altitude - h;
        if distance_max <= distance_min {
            let t_this = self.solution_general(distance_max, dh);
            if t_this != BIG {
                *intercept_distance = distance_max;
                return t_this;
            }
            return -1.0;
        }
        let mut aaih = InterceptHorizontal {
            perf: self,
            d_min: distance_min,
            dh,
            xmin: distance_min,
            xmax: distance_max,
        };
        aaih.solve(intercept_distance)
    }

    fn solution_exists(&self, distance_max: f64, altitude: f64, h_min: f64, h_max: f64) -> bool {
        if altitude - h_max > 0.0
            && std_max(self.get_cruise_descent(), self.get_descent_rate()) + self.vertical_tolerance <= 0.0
        {
            return false;
        }
        if h_min - altitude > 0.0
            && std_max(self.get_climb_rate(), -self.get_cruise_descent()) + self.vertical_tolerance <= 0.0
        {
            return false;
        }
        if distance_max > 0.0 && self.get_cruise_speed() <= 0.0 {
            return false;
        }
        true
    }
}

struct InterceptVertical<'a> {
    perf: &'a AirspaceAircraftPerformance,
    distance: f64,
    alt: f64,
    h_min: f64,
    xmin: f64,
    xmax: f64,
}

impl ZeroFinder for InterceptVertical<'_> {
    fn xmin(&self) -> f64 {
        self.xmin
    }
    fn xmax(&self) -> f64 {
        self.xmax
    }
    fn tolerance(&self) -> f64 {
        1.0
    }
    fn f(&mut self, h: f64) -> f64 {
        self.perf.solution_general(self.distance, self.alt - h)
    }
}

impl InterceptVertical<'_> {
    fn solve(&mut self, h: &mut f64) -> FloatDuration {
        let h_this = self.find_min(self.h_min);
        let t: FloatDuration = self.f(h_this);
        if t < BIG {
            *h = h_this;
            return t;
        }
        -1.0
    }
}

struct InterceptHorizontal<'a> {
    perf: &'a AirspaceAircraftPerformance,
    d_min: f64,
    dh: f64,
    xmin: f64,
    xmax: f64,
}

impl ZeroFinder for InterceptHorizontal<'_> {
    fn xmin(&self) -> f64 {
        self.xmin
    }
    fn xmax(&self) -> f64 {
        self.xmax
    }
    fn tolerance(&self) -> f64 {
        1.0
    }
    fn f(&mut self, distance: f64) -> f64 {
        self.perf.solution_general(distance, self.dh)
    }
}

impl InterceptHorizontal<'_> {
    fn solve(&mut self, distance: &mut f64) -> FloatDuration {
        let distance_this = self.find_min(self.d_min);
        let t: FloatDuration = self.f(distance_this);
        if t < BIG {
            *distance = distance_this;
            return t;
        }
        -1.0
    }
}
