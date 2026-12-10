// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! `Replay/TaskAutoPilot.cpp/.hpp`
//!
//! Die Parameter (`const AutopilotParameters &parms` im Original) werden bei jedem Aufruf als Verweis
//! übergeben, weil `DemoReplay` sie nach dem Bau des Piloten noch ändert. Die leeren virtuellen
//! Haken `OnManualAdvance`/`OnModeChange`/`OnClose` haben im Original keine Überschreibung und entfallen.
//! Der Zufall (`rand()`) kommt aus dem Zustand von `engine_task` (`cpp_rand`), den auch die
//! Beobachtungszonen benutzen: `GetRandomOZPoint` und das Kursrauschen ziehen aus derselben Folge.

use crate::task_accessor::TaskAccessor;
use engine_glide::{AircraftState, FloatDuration};
use engine_task::observation_zones::cpp_rand;
use geo_core::{GeoPoint, GeoVector};
use math_core::{Angle, Filter};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AutopilotParameters {
    pub bearing_noise: f64,
    pub target_noise: f64,
    pub turn_speed: f64,
    pub sink_factor: f64,
    pub climb_factor: f64,
    pub start_alt: f64,
    pub enable_bestcruisetrack: bool,
    pub goto_target: bool,
}

impl Default for AutopilotParameters {
    fn default() -> Self {
        Self::new()
    }
}

impl AutopilotParameters {
    /// Konstruktor: Vorgaben der Elementinitialisierer, dann `SetRealistic()`.
    pub fn new() -> Self {
        let mut p = Self {
            bearing_noise: 0.0,
            target_noise: 0.1,
            turn_speed: 0.0,
            sink_factor: 1.0,
            climb_factor: 1.0,
            start_alt: 1500.0,
            enable_bestcruisetrack: false,
            goto_target: false,
        };
        p.set_realistic();
        p
    }

    pub fn set_ideal(&mut self) {
        self.bearing_noise = 0.0;
        self.turn_speed = 90.0;
    }

    pub fn set_realistic(&mut self) {
        self.bearing_noise = 20.0;
        self.turn_speed = 12.0;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AcState {
    Climb = 0,
    Cruise,
    FinalGlide,
}

pub struct TaskAutoPilot {
    // AbstractAutoPilot
    pub location_start: GeoPoint,
    pub location_previous: GeoPoint,
    pub heading: Angle,
    // TaskAutoPilot
    pub acstate: AcState,
    pub awp: u32,
    heading_filter: Filter,
    #[allow(dead_code)]
    climb_rate: f64,
    speed_factor: f64,
    w: [GeoPoint; 2],
}

/// `std::clamp(v, lo, hi)`
fn std_clamp(v: f64, lo: f64, hi: f64) -> f64 {
    if v < lo {
        lo
    } else if hi < v {
        hi
    } else {
        v
    }
}

impl Default for TaskAutoPilot {
    fn default() -> Self {
        Self::new()
    }
}

impl TaskAutoPilot {
    pub fn new() -> Self {
        Self {
            location_start: GeoPoint::zero(),
            location_previous: GeoPoint::zero(),
            heading: Angle::zero(),
            acstate: AcState::Cruise,
            awp: 0,
            heading_filter: Filter::with_params(8.0, true),
            climb_rate: 2.0,
            speed_factor: 1.0,
            w: [GeoPoint::zero(); 2],
        }
    }

    pub fn set_default_location(&mut self, default_location: &GeoPoint) {
        self.location_start = *default_location;
        self.location_previous = *default_location;
        self.location_previous.latitude -= Angle::degrees(1.0);
    }

    pub fn set_speed_factor(&mut self, f: f64) {
        self.speed_factor = f;
    }

    pub fn start(&mut self, parms: &AutopilotParameters, task: &TaskAccessor) {
        // construct list of places we will fly to.
        if task.is_ordered() {
            // this pilot is inaccurate, he flies to a random point in the OZ,
            // and starts in the start OZ.
            self.w[1] = task.get_random_oz_point(0, parms.target_noise);
            self.w[0] = task.get_random_oz_point(1, parms.target_noise);
        } else {
            // for non-ordered tasks, start at the default location
            self.w[1] = self.location_start;
            if task.is_empty() {
                // go somewhere nearby
                self.w[0] = self.location_previous;
            } else {
                // go directly to the target
                self.w[0] = task.get_random_oz_point(0, parms.target_noise);
            }
        }

        // pick up the locations from the task to be used to initialise the aircraft simulator
        self.location_start = self.get_start_location(task, false);
        self.location_previous = self.get_start_location(task, false);

        self.awp = 0;

        // reset the heading
        self.heading = Angle::zero();
        self.heading_filter.reset(0.0);

        self.acstate = AcState::Cruise;
    }

    fn get_start_location(&self, task: &TaskAccessor, previous: bool) -> GeoPoint {
        if !previous && task.is_ordered() {
            // set start location to 200 meters directly behind start
            let brg = self.w[0].bearing(&self.w[1]);
            return GeoVector::new(200.0, brg).end_point(&self.w[1]);
        }
        self.w[0]
    }

    fn has_target(&self, parms: &AutopilotParameters) -> bool {
        parms.goto_target && self.awp > 0
    }

    /// Das Original (TaskAutoPilot.cpp:93) prueft zuerst `HasTarget` und liefert dann den aktiven
    /// Punkt; der einzige Aufrufer (Zeile 174) ruft nur im else-Zweig von `HasTarget`, der
    /// Sonderfall ist also unerreichbar.
    pub fn get_target(&self) -> GeoPoint {
        // head towards the rough location
        self.w[0]
    }

    fn get_heading_deviation(&mut self, parms: &AutopilotParameters) -> Angle {
        let noise_mag = if self.acstate == AcState::Climb { parms.bearing_noise / 2.0 } else { parms.bearing_noise };
        // rand() / RAND_MAX in double (RAND_MAX = 2147483647)
        let r = 2.0 * (cpp_rand() as f64) / 2147483647.0 - 1.0;
        let deviation = self.heading_filter.update(noise_mag * r);
        Angle::degrees(deviation).as_delta()
    }

    pub fn update_mode(&mut self, task: &TaskAccessor, state: &AircraftState) {
        match self.acstate {
            AcState::Cruise => {
                // XXX this condition is probably broken
                if self.awp > 0 && task.get_remaining_altitude_difference() >= 0.0 {
                    self.acstate = AcState::FinalGlide;
                } else if state.altitude <= task.get_target_height() {
                    self.acstate = AcState::Climb;
                }
            }
            AcState::FinalGlide => {
                if task.get_remaining_altitude_difference() < -20.0 {
                    self.acstate = AcState::Climb;
                }
            }
            AcState::Climb => {
                // XXX this condition is probably broken
                if self.awp > 0 && task.get_remaining_altitude_difference() >= 0.0 {
                    self.acstate = AcState::FinalGlide;
                } else if state.altitude >= 1500.0 {
                    self.acstate = AcState::Cruise;
                }
            }
        }
    }

    fn update_cruise_bearing(
        &mut self,
        parms: &AutopilotParameters,
        task: &TaskAccessor,
        state: &AircraftState,
        timestep: FloatDuration,
    ) {
        let stat = task.get_leg_stats();
        let bct = stat.solution_remaining.cruise_track_bearing;
        let mut bearing;

        if self.has_target(parms) {
            bearing = stat.solution_remaining.vector.bearing;

            if parms.enable_bestcruisetrack && stat.solution_remaining.vector.distance > 1000.0 {
                bearing = bct;
            }
        } else {
            bearing = state.location.bearing(&self.get_target());
        }

        if state.wind.norm > 0.0 && state.true_airspeed > 0.0 {
            let sintheta = (state.wind.bearing - bearing).sin();
            if sintheta.abs() > 0.0001 {
                bearing += Angle::asin(sintheta * state.wind.norm / state.true_airspeed);
            }
        }

        let diff = (bearing - self.heading).as_delta();
        let d = diff.degrees_value();
        let max_turn = parms.turn_speed * timestep;
        self.heading += Angle::degrees(std_clamp(d, -max_turn, max_turn));
        if parms.bearing_noise > 0.0 {
            let dev = self.get_heading_deviation(parms);
            self.heading += dev * timestep;
        }

        self.heading = self.heading.as_bearing();
    }

    pub fn update_state(
        &mut self,
        parms: &AutopilotParameters,
        task: &TaskAccessor,
        state: &mut AircraftState,
        timestep: FloatDuration,
    ) {
        let glide_polar = task.get_glide_polar();

        match self.acstate {
            AcState::Cruise | AcState::FinalGlide => {
                let stat = task.get_leg_stats();
                if stat.solution_remaining.v_opt > 0.0 {
                    state.true_airspeed = stat.solution_remaining.v_opt * self.speed_factor;
                } else {
                    state.true_airspeed = glide_polar.get_v_best_ld();
                }

                state.vario = -glide_polar.sink_rate(state.true_airspeed) * parms.sink_factor;
                self.update_cruise_bearing(parms, task, state, timestep);
            }
            AcState::Climb => {
                state.true_airspeed = glide_polar.get_v_min();
                let d = parms.turn_speed * timestep;
                if d < 360.0 {
                    self.heading += Angle::degrees(d);
                }

                if parms.bearing_noise > 0.0 {
                    let dev = self.get_heading_deviation(parms);
                    self.heading += dev * timestep;
                }

                self.heading = self.heading.as_bearing();
                state.vario = self.climb_rate * parms.climb_factor;
            }
        }

        state.netto_vario = state.vario + glide_polar.sink_rate(state.true_airspeed);
    }

    fn is_far_from_target(&self, parms: &AutopilotParameters, task: &TaskAccessor, state: &AircraftState) -> bool {
        // are we considered close to the target?
        if task.is_empty() || !task.get_leg_stats().remaining.is_defined() {
            return self.w[0].distance_s(&state.location) > state.ground_speed;
        }

        let d_far = task.get_leg_stats().remaining.get_distance() > 100.0;

        if !task.is_ordered() {
            // cheat for non-ordered tasks
            return d_far;
        }

        let entered = self.awp >= task.size() || task.has_entered(self.awp);

        if self.has_target(parms) {
            return d_far || !entered;
        }

        let dc = self.w[0].distance_s(&state.location);
        if self.awp == 0 {
            return dc > state.ground_speed;
        }

        dc > state.ground_speed || !entered
    }

    fn do_advance(&mut self, parms: &AutopilotParameters, task: &mut TaskAccessor) -> bool {
        if task.is_ordered() && self.awp == 0 {
            self.awp += 1;
        }

        self.awp += 1;

        if self.has_finished(task) {
            return false;
        }

        task.set_active_task_point(self.awp);
        self.get_awp(parms, task);

        true
    }

    fn has_finished(&self, task: &TaskAccessor) -> bool {
        if task.is_finished() {
            return true;
        }

        if task.is_ordered() { self.awp >= task.size() } else { self.awp >= 1 }
    }

    fn advance_if_required(&mut self, parms: &AutopilotParameters, task: &mut TaskAccessor) {
        let mut manual_start = false;

        if task.is_started() && task.get_active_task_point_index() == 0 {
            manual_start = true;
            self.awp += 1;
        }

        if (self.has_target(parms) || manual_start) && task.get_active_task_point_index() < self.awp {
            // manual advance
            task.set_active_task_point(self.awp);
            self.get_awp(parms, task);
        }

        if task.get_active_task_point_index() > self.awp {
            self.awp = task.get_active_task_point_index();
            self.get_awp(parms, task);
        }
    }

    fn get_awp(&mut self, parms: &AutopilotParameters, task: &TaskAccessor) {
        self.w[0] = task.get_random_oz_point(self.awp, parms.target_noise);
    }

    fn update_computer(&mut self, parms: &AutopilotParameters, task: &mut TaskAccessor, state: &AircraftState) -> bool {
        if !self.is_far_from_target(parms, task, state) {
            return self.do_advance(parms, task);
        }

        self.advance_if_required(parms, task);

        !self.has_finished(task)
    }

    pub fn update_autopilot(
        &mut self,
        parms: &AutopilotParameters,
        task: &mut TaskAccessor,
        state: &AircraftState,
    ) -> bool {
        self.update_mode(task, state);
        self.update_computer(parms, task, state)
    }
}
