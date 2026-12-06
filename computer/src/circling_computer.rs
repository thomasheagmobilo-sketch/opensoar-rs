// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Computer/CirclingComputer.{hpp,cpp}

use crate::settings::CirclingSettings;
use crate::state::{CirclingInfo, CirclingMode, FlyingState, MoreData};
use basis_core::time::delta_time::DeltaTime;
use basis_core::TimeStamp;
use geo_core::GeoPoint;
use math_core::low_pass_filter::low_pass_filter;
use math_core::Angle;
use nmea::ext::{FLIGHT_CIRCLING, FLIGHT_CRUISE};
use nmea::info::NmeaInfo;

fn min_turn_rate() -> Angle {
    Angle::degrees(4.0)
}

/// std::clamp(v, lo, hi) = (v < lo) ? lo : (hi < v) ? hi : v
fn clamp_angle(v: Angle, lo: Angle, hi: Angle) -> Angle {
    if v < lo {
        lo
    } else if hi < v {
        hi
    } else {
        v
    }
}

pub struct CirclingComputer {
    pub turn_rate_delta_time: DeltaTime,
    pub last_track: Angle,
    pub last_heading: Angle,
    pub turning_delta_time: DeltaTime,
    pub turn_start_time: TimeStamp,
    pub turn_start_location: GeoPoint,
    pub turn_start_energy_height: f64,
    pub turn_start_altitude: f64,
    pub percent_delta_time: DeltaTime,
    pub min_altitude: f64,
    pub stf_switch_state: i16,
}

impl CirclingComputer {
    /// memset(0)
    pub fn zeroed() -> Self {
        Self {
            turn_rate_delta_time: DeltaTime::new(),
            last_track: Angle::zero(),
            last_heading: Angle::zero(),
            turning_delta_time: DeltaTime::new(),
            turn_start_time: TimeStamp::new(0.0),
            turn_start_location: GeoPoint::zero(),
            turn_start_energy_height: 0.0,
            turn_start_altitude: 0.0,
            percent_delta_time: DeltaTime::new(),
            min_altitude: 0.0,
            stf_switch_state: 0,
        }
    }

    pub fn reset(&mut self) {
        self.turn_rate_delta_time.reset();
        self.turning_delta_time.reset();
        self.percent_delta_time.reset();
        self.reset_stats();
    }

    pub fn reset_stats(&mut self) {
        self.min_altitude = 0.0;
    }

    pub fn turn_rate(&mut self, circling_info: &mut CirclingInfo, basic: &NmeaInfo, flight: &FlyingState) {
        if !basic.time_available.is_valid() || !flight.flying || !self.turn_rate_delta_time.is_defined() {
            circling_info.turn_rate = Angle::zero();
            circling_info.turn_rate_heading = Angle::zero();
            circling_info.turn_rate_smoothed = Angle::zero();
            circling_info.turn_rate_heading_smoothed = Angle::zero();

            self.last_track = basic.track;
            self.last_heading = basic.attitude.heading;

            // initialize turn_rate_delta_time on first call
            if basic.time_available.is_valid() {
                self.turn_rate_delta_time.update(basic.time, 1.0 / 3.0, 10.0);
            }

            return;
        }

        let dt = self.turn_rate_delta_time.update(basic.time, 1.0 / 3.0, 10.0);
        if dt < 0.0 {
            circling_info.turn_rate = Angle::zero();
            circling_info.turn_rate_heading = Angle::zero();
            circling_info.turn_rate_smoothed = Angle::zero();
            circling_info.turn_rate_heading_smoothed = Angle::zero();

            self.last_track = basic.track;
            self.last_heading = basic.attitude.heading;
            return;
        }

        if dt > 0.0 {
            circling_info.turn_rate = (basic.track - self.last_track).as_delta() / dt;
            circling_info.turn_rate_heading = (basic.attitude.heading - self.last_heading).as_delta() / dt;

            // JMW limit rate to 50 deg per second otherwise a big spike
            // will cause spurious lock on circling for a long time
            let mut turn_rate =
                clamp_angle(circling_info.turn_rate, Angle::degrees(-50.0), Angle::degrees(50.0));

            // Make the turn rate more smooth using the LowPassFilter
            let mut smoothed =
                low_pass_filter(circling_info.turn_rate_smoothed.native_value(), turn_rate.native_value(), 0.3);
            circling_info.turn_rate_smoothed = Angle::native(smoothed);

            // Makes smoothing of heading turn rate
            turn_rate = clamp_angle(circling_info.turn_rate_heading, Angle::degrees(-50.0), Angle::degrees(50.0));

            // Make the heading turn rate more smooth using the LowPassFilter
            smoothed = low_pass_filter(
                circling_info.turn_rate_heading_smoothed.native_value(),
                turn_rate.native_value(),
                0.3,
            );
            circling_info.turn_rate_heading_smoothed = Angle::native(smoothed);

            self.last_track = basic.track;
            self.last_heading = basic.attitude.heading;
        }
    }

    pub fn turning(
        &mut self,
        circling_info: &mut CirclingInfo,
        basic: &MoreData,
        flight: &FlyingState,
        settings: &CirclingSettings,
    ) {
        // You can't be circling unless you're flying
        if !basic.time_available.is_valid() || !flight.flying {
            return;
        }

        let dt = self.turning_delta_time.update(basic.time, 0.0, 0.0);
        if dt <= 0.0 {
            return;
        }

        circling_info.turning = circling_info.turn_rate_smoothed.absolute() >= min_turn_rate();

        // Force cruise or climb mode if external device says so
        let mut force_cruise = false;
        let mut force_circling = false;
        if settings.external_trigger_cruise_enabled && !basic.gps.replay {
            let fm = basic.switch_state.flight_mode;
            if fm == FLIGHT_CIRCLING {
                force_circling = true;
            } else if fm == FLIGHT_CRUISE {
                force_cruise = true;
            }
        }

        // Zustandsautomat mit fallthrough (CRUISE -> POSSIBLE_CLIMB, CLIMB -> POSSIBLE_CRUISE)
        let mut mode = circling_info.turn_mode;
        let mut go_on = true;
        while go_on {
            go_on = false;
            match mode {
                CirclingMode::Cruise => {
                    // If (in cruise mode and beginning of circling detected)
                    if circling_info.turning || force_circling {
                        // Remember the start values of the turn
                        self.turn_start_time = basic.time;
                        self.turn_start_location = basic.location;
                        self.turn_start_altitude = basic.nav_altitude;
                        self.turn_start_energy_height = basic.energy_height;
                        circling_info.turn_mode = CirclingMode::PossibleClimb;
                    }

                    if force_circling {
                        mode = CirclingMode::PossibleClimb;
                        go_on = true;
                    }
                }
                CirclingMode::PossibleClimb => {
                    if force_cruise {
                        circling_info.turn_mode = CirclingMode::Cruise;
                    } else if circling_info.turning || force_circling {
                        if (basic.time - self.turn_start_time) > settings.cruise_to_circling_mode_switch_threshold
                            || force_circling
                        {
                            // yes, we are certain now that we are circling
                            circling_info.circling = true;

                            // JMW Transition to climb
                            circling_info.turn_mode = CirclingMode::Climb;

                            // Remember the start values of the climbing period
                            circling_info.climb_start_location = self.turn_start_location;
                            circling_info.climb_start_altitude = self.turn_start_altitude;
                            circling_info.climb_start_altitude_te =
                                self.turn_start_altitude + self.turn_start_energy_height;
                            circling_info.climb_start_time = self.turn_start_time;
                        }
                    } else {
                        // nope, not turning, so go back to cruise
                        circling_info.turn_mode = CirclingMode::Cruise;
                    }
                }
                CirclingMode::Climb => {
                    if !circling_info.turning || force_cruise {
                        // Remember the end values of the turn
                        self.turn_start_time = basic.time;
                        self.turn_start_location = basic.location;
                        self.turn_start_altitude = basic.nav_altitude;
                        self.turn_start_energy_height = basic.energy_height;

                        // JMW Transition to cruise, due to not properly turning
                        circling_info.turn_mode = CirclingMode::PossibleCruise;
                    }

                    if force_cruise {
                        mode = CirclingMode::PossibleCruise;
                        go_on = true;
                    }
                }
                CirclingMode::PossibleCruise => {
                    if force_circling {
                        circling_info.turn_mode = CirclingMode::Climb;
                    } else if !circling_info.turning || force_cruise {
                        if basic.time - self.turn_start_time > settings.circling_to_cruise_mode_switch_threshold
                            || force_cruise
                        {
                            // yes, we are certain now that we are cruising again
                            circling_info.circling = false;

                            // Transition to cruise
                            circling_info.turn_mode = CirclingMode::Cruise;
                            circling_info.cruise_start_location = self.turn_start_location;
                            circling_info.cruise_start_altitude = self.turn_start_altitude;
                            circling_info.cruise_start_altitude_te =
                                self.turn_start_altitude + self.turn_start_energy_height;
                            circling_info.cruise_start_time = self.turn_start_time;
                        }
                    } else {
                        // nope, we are circling again
                        // JMW Transition back to climb, because we are turning again
                        circling_info.turn_mode = CirclingMode::Climb;
                    }
                }
            }
        }
    }

    pub fn percent_circling(&mut self, basic: &MoreData, flight: &FlyingState, circling_info: &mut CirclingInfo) {
        if !basic.time_available.is_valid() {
            return;
        }

        // JMW circling % only when really circling,
        // to prevent bad stats due to flap switches and dolphin soaring

        let dt = self.percent_delta_time.update(basic.time, 0.0, 0.0);
        if dt <= 0.0 {
            return;
        }

        // don't increment the accumulators unless actually flying
        if !flight.flying {
            return;
        }

        // if (Circling)
        if circling_info.circling && circling_info.turning {
            // Add time step to the circling time
            circling_info.time_circling += dt;

            // Add the Vario signal to the total climb height
            circling_info.total_height_gain += basic.gps_vario * dt;

            if basic.gps_vario >= 0.0 {
                circling_info.time_climb_circling += dt;
            }
        } else {
            // Add time step to the cruise time
            circling_info.time_cruise += dt;

            if basic.gps_vario >= 0.0 {
                circling_info.time_climb_noncircling += dt;
            }
        }

        let time_total = circling_info.time_cruise + circling_info.time_circling;

        // Calculate the circling and non-circling percentages
        if time_total > 0.0 {
            circling_info.circling_percentage = 100.0 * circling_info.time_circling / time_total;
            circling_info.circling_climb_percentage = 100.0 * circling_info.time_climb_circling / time_total;
            circling_info.noncircling_climb_percentage = 100.0 * circling_info.time_climb_noncircling / time_total;
        } else {
            circling_info.circling_percentage = -1.0;
            circling_info.circling_climb_percentage = -1.0;
            circling_info.noncircling_climb_percentage = -1.0;
        }
    }

    pub fn max_height_gain(&mut self, basic: &MoreData, flight: &FlyingState, circling_info: &mut CirclingInfo) {
        if !basic.nav_altitude_available() || !flight.flying {
            return;
        }

        if self.min_altitude > 0.0 {
            let height_gain = basic.nav_altitude - self.min_altitude;
            // std::max(a, b) = (a < b) ? b : a
            circling_info.max_height_gain = if height_gain < circling_info.max_height_gain {
                circling_info.max_height_gain
            } else {
                height_gain
            };
        } else {
            self.min_altitude = basic.nav_altitude;
        }

        // std::min(a, b) = (b < a) ? b : a
        self.min_altitude = if self.min_altitude < basic.nav_altitude { self.min_altitude } else { basic.nav_altitude };
    }
}
