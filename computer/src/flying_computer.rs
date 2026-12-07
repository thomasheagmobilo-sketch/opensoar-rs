// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Computer/FlyingComputer.{hpp,cpp}

use crate::state::{DerivedInfo, FlyingState, MoreData};
use crate::state_clock::StateClock;
use basis_core::time::delta_time::DeltaTime;
use basis_core::TimeStamp;
use engine_glide::navigation::aircraft::AircraftState;
use geo_core::GeoPoint;
use nmea::info::NmeaInfo;

pub struct FlyingComputer {
    pub delta_time: DeltaTime,

    /// Time since the aircraft was last stationary/moving etc.
    pub stationary_clock: StateClock<60, 5>,
    pub moving_clock: StateClock<30, 5>,
    pub climbing_clock: StateClock<20, 5>,

    pub moving_since: TimeStamp,
    pub moving_at: GeoPoint,
    pub moving_altitude: f64,

    pub stationary_since: TimeStamp,
    pub stationary_at: GeoPoint,

    pub powered_since: TimeStamp,
    pub powered_at: GeoPoint,

    pub unpowered_since: TimeStamp,
    pub unpowered_at: GeoPoint,

    pub climbing_altitude: f64,

    pub sinking_since: TimeStamp,
    pub sinking_location: GeoPoint,
    pub sinking_altitude: f64,

    pub last_ground_altitude: f64,
}

/// std::max(a, b) = (a < b) ? b : a
fn cmax(a: f64, b: f64) -> f64 {
    if a < b {
        b
    } else {
        a
    }
}


fn check_take_off_speed(takeoff_speed: f64, basic: &NmeaInfo) -> bool {
    let speed = if basic.airspeed_available.is_valid() {
        if basic.airspeed_real || basic.ground_speed >= takeoff_speed / 4.0 {
            cmax(basic.true_airspeed, basic.ground_speed)
        } else {
            // at low ground speeds and an (unreal) airspeed vector derived
            // from the wind vector, take only half of the wind vector into
            // account, to reduce the risk of false negative landing
            // detections due to bogus wind vectors
            (basic.true_airspeed + basic.ground_speed) / 2.0
        }
    } else {
        basic.ground_speed
    };

    // Speed too high for being on the ground
    speed >= takeoff_speed
}

/// After take-off has been detected, we check if the ground speed goes
/// below a certain threshold that indicates the aircraft has ceased
/// flying.  To avoid false positives while wave/ridge soaring, this
/// threshold is half of the given take-off speed.
fn check_landing_speed(takeoff_speed: f64, basic: &NmeaInfo) -> bool {
    !check_take_off_speed(takeoff_speed / 2.0, basic)
}

fn check_altitude_agl(calculated: &DerivedInfo) -> bool {
    calculated.terrain.altitude_agl_valid && calculated.terrain.altitude_agl >= 300.0
}

impl FlyingComputer {
    /// memset(0)
    pub fn zeroed() -> Self {
        Self {
            delta_time: DeltaTime::new(),
            stationary_clock: StateClock::zeroed(),
            moving_clock: StateClock::zeroed(),
            climbing_clock: StateClock::zeroed(),
            moving_since: TimeStamp::new(0.0),
            moving_at: GeoPoint::zero(),
            moving_altitude: 0.0,
            stationary_since: TimeStamp::new(0.0),
            stationary_at: GeoPoint::zero(),
            powered_since: TimeStamp::new(0.0),
            powered_at: GeoPoint::zero(),
            unpowered_since: TimeStamp::new(0.0),
            unpowered_at: GeoPoint::zero(),
            climbing_altitude: 0.0,
            sinking_since: TimeStamp::new(0.0),
            sinking_location: GeoPoint::zero(),
            sinking_altitude: 0.0,
            last_ground_altitude: 0.0,
        }
    }

    pub fn reset(&mut self) {
        self.delta_time.reset();
        self.stationary_clock.clear();
        self.moving_clock.clear();
        self.climbing_clock.clear();
        self.moving_since = TimeStamp::undefined();
        self.stationary_since = TimeStamp::undefined();
        self.climbing_altitude = 0.0;
        self.sinking_since = TimeStamp::undefined();
        self.powered_since = TimeStamp::undefined();
        self.unpowered_since = TimeStamp::undefined();
        self.last_ground_altitude = -1.0;
    }

    fn check_release(&mut self, state: &mut FlyingState, time: TimeStamp, location: &GeoPoint, altitude: f64) {
        if !state.flying || state.release_time.is_defined() || self.stationary_clock.is_defined() {
            return;
        }

        if !self.sinking_since.is_defined() {
            self.sinking_since = time;
            self.sinking_location = *location;
            self.sinking_altitude = altitude;
            return;
        }

        if time < self.sinking_since || altitude >= self.sinking_altitude {
            // cancel release detection when the aircraft has been climbing
            // more than it has lost recently
            self.sinking_since = TimeStamp::undefined();
            return;
        }

        if time - self.sinking_since >= 10.0 {
            // assume release from tow if aircraft has not gained any height
            // for 10 seconds; there will be false negatives if the glider
            // enters a thermal right after releasing
            state.release_time = self.sinking_since;
            state.release_location = self.sinking_location;
            state.far_location.set_invalid();
            state.far_distance = -1.0;
        }
    }

    fn check(&mut self, state: &mut FlyingState, time: TimeStamp) {
        // Logic to detect takeoff and landing is as follows:
        //
        //   detect takeoff when above threshold speed for 10 seconds
        //
        //   detect landing when below threshold speed for 30 seconds

        if !state.flying {
            // We are moving for 10sec now
            if self.moving_clock.ge(10.0) {
                // We certainly must be flying after 10sec movement
                state.flying = true;
                state.takeoff_time = self.moving_since;
                state.takeoff_location = self.moving_at;
                state.takeoff_altitude = self.moving_altitude;
                state.flight_time = 0.0;

                // when a new flight starts, forget the old release and power-on/off time
                state.release_time = TimeStamp::undefined();
                state.power_on_time = TimeStamp::undefined();
                state.power_off_time = TimeStamp::undefined();

                state.far_location.set_invalid();
                state.far_distance = -1.0;
            }
        } else {
            // update time of flight
            state.flight_time = time - state.takeoff_time;

            // We are not moving anymore for 60sec now
            if !self.moving_clock.is_defined() {
                // We are probably not flying anymore
                state.flying = false;
                state.flight_time = self.stationary_since - state.takeoff_time;
                state.landing_time = self.stationary_since;
                state.landing_location = self.stationary_at;
            }
        }

        // If we are not certainly flying we are probably on the ground
        // To make sure that we are, wait for 10sec to make sure there
        // is no more movement
        state.on_ground = !state.flying && self.stationary_clock.ge(10.0);
    }

    fn moving(&mut self, state: &mut FlyingState, time: TimeStamp, dt: f64, location: &GeoPoint, altitude: f64) {
        // Increase InFlight countdown for further evaluation
        self.moving_clock.add(dt);

        if !self.moving_since.is_defined() {
            self.moving_since = time;
            self.moving_at = *location;
            self.moving_altitude = altitude;
        }

        // We are moving so we are certainly not on the ground
        self.stationary_clock.clear();
        self.stationary_since = TimeStamp::undefined();

        // Update flying state
        self.check(state, time);
    }

    fn stationary(&mut self, state: &mut FlyingState, time: TimeStamp, dt: f64, location: &GeoPoint) {
        // Decrease InFlight countdown for further evaluation
        if self.moving_clock.is_defined() {
            self.moving_clock.subtract(dt);

            if !self.moving_clock.is_defined() {
                self.moving_since = TimeStamp::undefined();
            }
        }

        self.stationary_clock.add(dt);

        if !self.stationary_since.is_defined() {
            self.stationary_since = time;
            self.stationary_at = *location;
        }

        // Update flying state
        self.check(state, time);
    }

    fn check_climbing(&mut self, dt: f64, altitude: f64) -> bool {
        if altitude > self.climbing_altitude + 0.1 {
            self.climbing_clock.add(dt);
        } else {
            self.climbing_clock.subtract(dt);
        }

        self.climbing_altitude = altitude;

        self.climbing_clock.ge(dt + 1.0)
    }

    fn check_powered(&mut self, _dt: f64, basic: &NmeaInfo, flying: &mut FlyingState) {
        if basic.engine_noise_level > 500 && !self.powered_since.is_defined() {
            self.powered_since = basic.time;
            self.powered_at = basic.location;
            self.unpowered_since = TimeStamp::undefined();
            self.unpowered_at.set_invalid();
        } else if basic.engine_noise_level <= 350 && !self.unpowered_since.is_defined() {
            self.unpowered_since = basic.time;
            self.unpowered_at = basic.location;
            self.powered_since = TimeStamp::undefined();
            self.powered_at.set_invalid();
        }

        if self.powered_since.is_defined() && !self.unpowered_since.is_defined() && basic.time - self.powered_since >= 30.0 {
            flying.powered = true;
            flying.power_on_time = self.powered_since;
            flying.power_on_location = self.powered_at;
        } else if self.unpowered_since.is_defined() && basic.time - self.unpowered_since >= 30.0 {
            flying.powered = false;
            flying.power_off_time = self.unpowered_since;
            flying.power_off_location = self.unpowered_at;
        }
    }

    pub fn compute(&mut self, takeoff_speed: f64, basic: &MoreData, calculated: &DerivedInfo, flying: &mut FlyingState) {
        let mut takeoff_speed = takeoff_speed;

        if !basic.time_available.is_valid() || !basic.location_available.is_valid() {
            return;
        }

        let dt = self.delta_time.update(basic.time, 0.5, 20.0);

        if dt < 0.0 {
            self.reset();
            flying.reset();
        }

        if dt <= 0.0 {
            return;
        }

        let any_altitude = basic.get_any_altitude();

        if !basic.airspeed_available.is_valid()
            && !calculated.terrain.altitude_agl_valid
            && any_altitude.is_some()
            && self.last_ground_altitude >= 0.0
            && any_altitude.unwrap_or(0.0) > self.last_ground_altitude + 250.0
        {
            // lower the threshold for "not moving" when the aircraft is high
            // above the take-off airfield and there's no airspeed probe; this
            // shall reduce the risk of false landing detection when flying in
            // strong head wind (e.g. ridge or wave)
            let dh = any_altitude.unwrap_or(0.0) - self.last_ground_altitude;
            if dh > 1000.0 {
                takeoff_speed /= 4.0;
            } else if dh > 500.0 {
                takeoff_speed /= 2.0;
            } else {
                takeoff_speed = takeoff_speed * 2.0 / 3.0;
            }
        }

        if check_take_off_speed(takeoff_speed, basic) || check_altitude_agl(calculated) {
            // Kurzschluss-Reihenfolge wie im Original
            let loc = basic.location;
            self.moving(flying, basic.time, dt, &loc, basic.get_any_altitude().unwrap_or(0.0));
        } else if !flying.flying
            || (check_landing_speed(takeoff_speed, basic)
                && (any_altitude.is_none() || !self.check_climbing(dt, any_altitude.unwrap())))
        {
            let loc = basic.location;
            self.stationary(flying, basic.time, dt, &loc);
        }

        if basic.engine_noise_level_available.is_valid() {
            self.check_powered(dt, basic, flying);
        }

        if let Some(alt) = any_altitude {
            if flying.on_ground {
                self.last_ground_altitude = alt;
            }

            let loc = basic.location;
            self.check_release(flying, basic.time, &loc, alt);
        } else {
            self.sinking_since = TimeStamp::undefined();
        }

        if flying.flying && flying.release_location.is_valid() {
            let distance = basic.location.distance(&flying.release_location);
            if distance > flying.far_distance {
                flying.far_location = basic.location;
                flying.far_distance = distance;
            }
        }
    }

    pub fn compute_state(&mut self, takeoff_speed: f64, state: &AircraftState, dt: f64, flying: &mut FlyingState) {
        if !state.time.is_defined() {
            return;
        }

        if state.ground_speed > takeoff_speed {
            self.moving(flying, state.time, dt, &state.location, state.altitude);
        } else {
            self.stationary(flying, state.time, dt, &state.location);
        }
    }

    pub fn finish(&mut self, flying: &mut FlyingState, time: TimeStamp) {
        if flying.flying && self.stationary_clock.ge(5.0) {
            self.moving_clock.clear();
        }

        self.check(flying, time);
    }
}
