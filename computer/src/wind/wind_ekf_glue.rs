// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Computer/Wind/WindEKFGlue.{hpp,cpp}

use super::wind_ekf::WindEkf;
use crate::state::{DerivedInfo, MoreData};
use basis_core::TimeStamp;
use geo_core::SpeedVector;
use math_core::{Angle, FloatPoint2D};
use nmea::validity::Validity;

const BLACKOUT_TIME: f64 = 3.0;

#[derive(Clone, Copy, Debug)]
pub struct WindEkfResult {
    pub wind: SpeedVector,
    pub quality: i32,
}

impl WindEkfResult {
    /// `Result(int _quality)`: wind bleibt unbestimmt (im Original uninitialisiert, hier Null)
    pub fn quality(q: i32) -> Self {
        Self { wind: SpeedVector::zero(), quality: q }
    }
}

#[derive(Clone)]
pub struct WindEkfGlue {
    pub ekf: WindEkf,
    pub reset_pending: bool,
    pub last_ground_speed_available: Validity,
    pub last_airspeed_available: Validity,
    pub i: u32,
    pub time_blackout: TimeStamp,
}

fn counter_to_quality(i: u32) -> u32 {
    if i >= 600 {
        4
    } else if i >= 120 {
        3
    } else if i >= 30 {
        2
    } else {
        1
    }
}

impl WindEkfGlue {
    /// memset(0), danach muss `reset()` gerufen werden (wie in WindComputer)
    pub fn zeroed() -> Self {
        Self {
            ekf: WindEkf::zeroed(),
            reset_pending: false,
            last_ground_speed_available: Validity::default(),
            last_airspeed_available: Validity::default(),
            i: 0,
            time_blackout: TimeStamp::new(0.0),
        }
    }

    pub fn reset(&mut self) {
        self.reset_pending = true;
        self.last_ground_speed_available.clear();
        self.last_airspeed_available.clear();
        self.i = 0;
        self.reset_blackout();
    }

    fn reset_blackout(&mut self) {
        self.time_blackout = TimeStamp::undefined();
    }

    fn in_blackout(&self, time: TimeStamp) -> bool {
        time < self.time_blackout
    }

    fn set_blackout(&mut self, time: TimeStamp) {
        self.time_blackout = time + BLACKOUT_TIME;
    }

    pub fn update(&mut self, basic: &MoreData, derived: &DerivedInfo) -> WindEkfResult {
        // @todo accuracy: correct TAS for vertical speed if dynamic pullup

        // reset if flight hasnt started or airspeed instrument not available
        if !derived.flight.flying {
            self.reset();
            return WindEkfResult::quality(0);
        }

        if !basic.track_available.is_valid()
            || !basic.ground_speed_available.is_valid()
            || !basic.airspeed_available.is_valid()
            || !basic.airspeed_real
            || basic.true_airspeed < 1.0
        {
            self.reset_blackout();
            return WindEkfResult::quality(0);
        }

        // Kurzschluss-Auswertung mit Seiteneffekt wie im Original
        if self.last_ground_speed_available.fix_time_warp(&basic.ground_speed_available, 300_000_000_000)
            || self.last_airspeed_available.fix_time_warp(&basic.airspeed_available, 300_000_000_000)
        {
            // time warp: start from scratch
            self.reset();
        }

        if !basic.ground_speed_available.modified(&self.last_ground_speed_available)
            || !basic.airspeed_available.modified(&self.last_airspeed_available)
        {
            // no updated speed values from instrument, don't invoke WindEKF
            return WindEkfResult::quality(0);
        }

        self.last_ground_speed_available = basic.ground_speed_available;
        self.last_airspeed_available = basic.airspeed_available;

        // temporary manoeuvering, dont append this point
        if derived.circling_info.circling {
            // reset the counter so the first wind estimate after circling
            // ends is delayed for another 10 seconds
            self.i = 0;
        }

        if derived.circling_info.turn_rate.absolute() > Angle::degrees(20.0)
            || (basic.acceleration.available
                && basic.acceleration.real
                && (basic.acceleration.g_load - 1.0).abs() > 0.3)
        {
            self.set_blackout(basic.clock);
            return WindEkfResult::quality(0);
        }

        if self.in_blackout(basic.clock) {
            return WindEkfResult::quality(0);
        }

        // clear blackout
        self.reset_blackout();

        if self.reset_pending {
            // do the postponed WindEKF reset
            self.reset_pending = false;
            self.ekf.init();
        }

        let (gps_east, gps_north) = basic.track.sin_cos();
        let gps_vel = FloatPoint2D {
            x: (gps_east * basic.ground_speed) as f32,
            y: (gps_north * basic.ground_speed) as f32,
        };

        self.ekf.update(basic.true_airspeed as f32, gps_vel);

        self.i = self.i.wrapping_add(1);
        if !self.i.is_multiple_of(10) {
            return WindEkfResult::quality(0);
        }

        let result = self.ekf.get_result();
        WindEkfResult {
            quality: counter_to_quality(self.i) as i32,
            wind: SpeedVector::from_xy(-(result.x as f64), -(result.y as f64)),
        }
    }
}
