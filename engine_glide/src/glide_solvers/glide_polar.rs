// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use basis_core::polar::PolarCoefficients;
use math_core::{Angle, Quadratic, ZeroFinder, sigmoid, square};

use crate::AircraftState;

use super::glide_result::GlideResult;
use super::glide_state::GlideState;

struct GlidePolarSpeedToFly<'a> {
    polar: &'a GlidePolar,
    net_sink_rate: f64,
    head_wind: f64,
    xmin: f64,
    xmax: f64,
}

impl<'a> GlidePolarSpeedToFly<'a> {
    fn new(
        polar: &'a GlidePolar,
        net_sink_rate: f64,
        head_wind: f64,
        vmin: f64,
        vmax: f64,
    ) -> Self {
        let xmin_arg = if 1.0 > vmin - head_wind {
            1.0
        } else {
            vmin - head_wind
        };
        Self {
            polar,
            net_sink_rate,
            head_wind,
            xmin: xmin_arg,
            xmax: vmax - head_wind,
        }
    }

    fn solve(&mut self, vstart: f64) -> f64 {
        let vopt = self.find_min(vstart);
        vopt + self.head_wind
    }
}

impl ZeroFinder for GlidePolarSpeedToFly<'_> {
    fn xmin(&self) -> f64 {
        self.xmin
    }

    fn xmax(&self) -> f64 {
        self.xmax
    }

    fn tolerance(&self) -> f64 {
        0.0001
    }

    fn f(&mut self, v: f64) -> f64 {
        (self.polar.m_sink_rate(v + self.head_wind) + self.net_sink_rate) / v
    }
}

#[derive(Clone, Debug)]
pub struct GlidePolar {
    mc: f64,
    inv_mc: f64,
    bugs: f64,
    ballast: f64,
    cruise_efficiency: f64,
    best_ld: f64,
    v_best_ld: f64,
    s_best_ld: f64,
    v_max: f64,
    s_max: f64,
    v_min: f64,
    s_min: f64,
    reference_polar: PolarCoefficients,
    polar: PolarCoefficients,
    ballast_ratio: f64,
    reference_mass: f64,
    empty_mass: f64,
    crew_mass: f64,
    wing_area: f64,
}

impl GlidePolar {
    pub fn new(mc: f64, bugs: f64, ballast: f64) -> Self {
        let mut result = Self {
            mc,
            inv_mc: 0.0,
            bugs,
            ballast,
            cruise_efficiency: 1.0,
            best_ld: 0.0,
            v_best_ld: 0.0,
            s_best_ld: 0.0,
            v_max: 75.0,
            s_max: 0.0,
            v_min: 0.0,
            s_min: 0.0,
            reference_polar: PolarCoefficients::new(0.00157, -0.0734, 1.48),
            polar: PolarCoefficients::invalid(),
            ballast_ratio: 0.3,
            reference_mass: 300.0,
            empty_mass: 300.0,
            crew_mass: 90.0,
            wing_area: 0.0,
        };
        result.update();
        result.set_mc(result.mc);
        result
    }

    pub fn invalid() -> Self {
        let mut result = Self::new(0.0, 1.0, 0.0);
        result.set_invalid();
        result
    }

    pub fn set_invalid(&mut self) {
        self.reference_polar.set_invalid();
        self.polar.set_invalid();
        self.update();
    }

    pub fn is_valid(&self) -> bool {
        self.v_min < self.v_max
    }

    pub fn get_s_min(&self) -> f64 {
        self.s_min
    }

    pub fn get_v_min(&self) -> f64 {
        self.v_min
    }

    pub fn get_v_max(&self) -> f64 {
        self.v_max
    }

    pub fn set_v_max(&mut self, v_max: f64, update: bool) {
        self.v_max = v_max;
        if update {
            self.update_s_max();
            self.update_s_min();
        }
    }

    pub fn get_s_max(&self) -> f64 {
        self.s_max
    }

    pub fn get_v_best_ld(&self) -> f64 {
        self.v_best_ld
    }

    pub fn get_s_best_ld(&self) -> f64 {
        self.s_best_ld
    }

    pub fn get_best_ld(&self) -> f64 {
        self.best_ld
    }

    pub fn get_best_glide_ratio_speed(&self, head_wind: f64) -> f64 {

        let s = head_wind * head_wind
            + (self.mc + self.polar.c + self.polar.b * head_wind) / self.polar.a;
        if s < 0.0 {
            return self.get_v_max();
        }

        head_wind + s.sqrt()
    }

    pub fn get_v_takeoff(&self) -> f64 {
        self.get_v_min() / 2.0
    }

    pub fn set_cruise_efficiency(&mut self, cruise_efficiency: f64) {
        self.cruise_efficiency = cruise_efficiency;
    }

    pub fn get_cruise_efficiency(&self) -> f64 {
        self.cruise_efficiency
    }

    pub fn set_bugs(&mut self, clean: f64) {
        self.bugs = clean;
        self.update();
    }

    pub fn get_bugs(&self) -> f64 {
        self.bugs
    }

    pub fn set_ballast(&mut self, ratio: f64) {
        self.set_ballast_litres(ratio * self.ballast_ratio * self.reference_mass);
    }

    pub fn set_ballast_litres(&mut self, litres: f64) {
        self.ballast = litres;
        self.update();
    }

    pub fn get_ballast(&self) -> f64 {
        self.ballast / (self.ballast_ratio * self.reference_mass)
    }

    pub fn has_ballast(&self) -> bool {
        self.ballast > 0.0
    }

    pub fn get_ballast_litres(&self) -> f64 {
        self.ballast
    }

    pub fn is_ballastable(&self) -> bool {
        self.ballast_ratio > 0.0
    }

    pub fn set_mc(&mut self, mc: f64) {
        self.mc = mc;
        if self.mc > 0.0 {
            self.inv_mc = 1.0 / self.mc;
        } else {
            self.inv_mc = 0.0;
        }

        if self.is_valid() {
            self.update_best_ld();
        }
    }

    pub fn get_mc(&self) -> f64 {
        self.mc
    }

    pub fn get_inv_mc(&self) -> f64 {
        self.inv_mc
    }

    pub fn get_total_mass(&self) -> f64 {
        self.empty_mass + self.crew_mass + self.get_ballast_litres()
    }

    pub fn get_wing_loading(&self) -> f64 {
        if self.wing_area > 0.0 {
            self.get_total_mass() / self.wing_area
        } else {
            0.0
        }
    }

    pub fn sink_rate(&self, v: f64) -> f64 {
        v * (v * self.polar.a + self.polar.b) + self.polar.c
    }

    pub fn sink_rate_n(&self, v: f64, n: f64) -> f64 {
        let w0 = self.sink_rate(v);
        let vl = self.v_best_ld / if self.v_best_ld / 2.0 > v {
            self.v_best_ld / 2.0
        } else {
            v
        };
        let value = w0 + (0.5 * v / self.best_ld) * (n * n - 1.0) * vl * vl;
        if value > 0.0 {
            value
        } else {
            0.0
        }
    }

    pub fn m_sink_rate(&self, v: f64) -> f64 {
        self.sink_rate(v) + self.mc
    }

    pub fn is_glide_possible(&self, task: &GlideState) -> bool {
        if task.altitude_difference <= 0.0 {
            return false;
        }

        if (self.v_best_ld + task.wind.norm) * task.altitude_difference
            < task.vector.distance * self.s_best_ld
        {
            return false;
        }

        true
    }

    #[allow(clippy::needless_late_init)] // Ablauf wie C++
    pub fn speed_to_fly_state(
        &self,
        state: &AircraftState,
        solution: &GlideResult,
        block_stf: bool,
    ) -> f64 {

        let v_stf: f64;
        let g_scaling = if block_stf {
            1.0
        } else {
            state.g_load.abs().sqrt()
        };

        if !block_stf && state.netto_vario > self.mc + self.s_min {
            v_stf = self.v_min;
        } else {
            let head_wind = if self.mc <= 0.0 && solution.is_defined() {
                solution.head_wind
            } else {
                0.0
            };
            let stf_sink_rate = if block_stf { 0.0 } else { -state.netto_vario };
            v_stf = self.speed_to_fly(stf_sink_rate, head_wind);
        }

        let scaled = v_stf * g_scaling;
        if self.v_min < scaled {
            scaled
        } else {
            self.v_min
        }
    }

    pub fn speed_to_fly(&self, stf_sink_rate_vario: f64, head_wind: f64) -> f64 {
        let mut solver =
            GlidePolarSpeedToFly::new(self, stf_sink_rate_vario, head_wind, self.v_min, self.v_max);
        solver.solve(self.v_max)
    }

    #[allow(clippy::manual_clamp)] // bitgleich zu C++: NaN/-0.0 wie std::min/max
    pub fn get_risk_mc(&self, height_fraction: f64, risk_gamma: f64) -> f64 {
        let low_limit = 0.1;
        let up_limit = 0.9;

        let height_fraction = if height_fraction < 0.0 {
            0.0
        } else if 1.0 < height_fraction {
            1.0
        } else {
            height_fraction
        };

        if risk_gamma < low_limit {
            return self.mc;
        } else if risk_gamma > up_limit {
            return height_fraction * self.mc;
        }

        let k = 1.0 / (risk_gamma * risk_gamma) - 1.0;
        self.mc * sigmoid(height_fraction * k) / sigmoid(k)
    }

    pub fn get_ld_over_ground_track(&self, track: Angle, wind: geo_core::SpeedVector) -> f64 {
        if wind.is_zero() {
            return self.best_ld;
        }

        let c_theta = (wind.bearing.reciprocal() - track).cos();
        let wind_ld = wind.norm / self.get_s_best_ld();

        let q = Quadratic::new_b_c(-2.0 * wind_ld * c_theta, square(wind_ld) - square(self.best_ld));
        if q.check() {
            let solution = q.solution_max();
            if solution > 0.0 {
                solution
            } else {
                0.0
            }
        } else {
            0.0
        }
    }

    pub fn get_ld_over_ground_state(&self, state: &AircraftState) -> f64 {
        self.get_ld_over_ground_track(state.track, state.wind)
    }

    pub fn get_next_leg_eq_thermal(&self, current_wind: f64, next_wind: f64) -> f64 {

        let no_wind_thermal = self.mc - (self.mc + self.s_best_ld) / self.v_best_ld * current_wind;

        let shifted_polar = PolarCoefficients::new(
            self.polar.a,
            self.polar.b - 2.0 * next_wind * self.polar.a,
            self.polar.c + next_wind * (next_wind * self.polar.a + self.polar.b),
        );

        let v_opt = ((shifted_polar.c + no_wind_thermal) / shifted_polar.a).sqrt();
        let s_opt = v_opt * (v_opt * shifted_polar.a + shifted_polar.b) + shifted_polar.c;
        no_wind_thermal + (s_opt + no_wind_thermal) / v_opt * next_wind
    }

    pub fn get_wing_area(&self) -> f64 {
        self.wing_area
    }

    pub fn set_wing_area(&mut self, wing_area: f64) {
        self.wing_area = wing_area;
    }

    pub fn get_reference_mass(&self) -> f64 {
        self.reference_mass
    }

    pub fn set_reference_mass(&mut self, reference_mass: f64, update: bool) {
        self.reference_mass = reference_mass;
        if update {
            self.update();
        }
    }

    pub fn get_dry_mass(&self) -> f64 {
        self.empty_mass + self.crew_mass
    }

    pub fn get_empty_mass(&self) -> f64 {
        self.empty_mass
    }

    pub fn set_empty_mass(&mut self, empty_mass: f64, update: bool) {
        self.empty_mass = empty_mass;
        if update {
            self.update();
        }
    }

    pub fn set_crew_mass(&mut self, crew_mass: f64, update: bool) {
        self.crew_mass = crew_mass;
        if update {
            self.update();
        }
    }

    pub fn get_crew_mass(&self) -> f64 {
        self.crew_mass
    }

    pub fn get_ballast_ratio(&self) -> f64 {
        self.ballast_ratio
    }

    pub fn set_ballast_ratio(&mut self, ballast_ratio: f64) {
        self.ballast_ratio = ballast_ratio;
    }

    pub fn get_coefficients(&self) -> PolarCoefficients {
        self.reference_polar
    }

    pub fn get_real_coefficients(&self) -> PolarCoefficients {
        self.polar
    }

    pub fn set_coefficients(&mut self, coeff: PolarCoefficients, update: bool) {
        self.reference_polar = coeff;
        if update {
            self.update();
        }
    }

    pub fn update(&mut self) {

        if !self.reference_polar.is_valid() {
            self.v_min = 0.0;
            self.v_max = 0.0;
            return;
        }

        let loading_factor = (self.get_total_mass() / self.reference_mass).sqrt();
        let inv_bugs = 1.0 / self.bugs;

        self.polar.a = inv_bugs * self.reference_polar.a / loading_factor;
        self.polar.b = inv_bugs * self.reference_polar.b;
        self.polar.c = inv_bugs * self.reference_polar.c * loading_factor;


        self.update_s_max();
        self.update_s_min();
    }

    pub fn get_average_speed(&self) -> f64 {
        let m = self.get_mc();
        if m > 0.0 {
            let v = self.get_v_best_ld();
            let d_s = self.get_s_best_ld();
            let rho = d_s / m;
            v / (1.0 + rho)
        } else {
            0.0
        }
    }

    fn update_s_max(&mut self) {
        self.s_max = self.sink_rate(self.v_max);
    }

    fn update_s_min(&mut self) {

        let min_sink_speed = -0.5 * self.polar.b / self.polar.a;
        self.v_min = if min_sink_speed < self.v_max {
            min_sink_speed
        } else {
            self.v_max
        };
        self.s_min = self.sink_rate(self.v_min);

        self.update_best_ld();
    }

    fn update_best_ld(&mut self) {

        let v = ((self.polar.c + self.mc) / self.polar.a).sqrt();
        self.v_best_ld = if v < self.v_min {
            self.v_min
        } else if self.v_max < v {
            self.v_max
        } else {
            v
        };
        self.s_best_ld = self.sink_rate(self.v_best_ld);
        self.best_ld = self.v_best_ld / self.s_best_ld;
    }
}
