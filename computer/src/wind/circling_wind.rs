// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Computer/Wind/CirclingWind.{hpp,cpp} (ursprünglich aus Cumulus)

use crate::state::{CirclingInfo, MoreData};
use basis_core::TimeStamp;
use geo_core::SpeedVector;
use math_core::{iround, square, Angle};
use nmea::validity::Validity;

pub const MAX_SAMPLES: usize = 50;

#[derive(Clone, Copy, Debug)]
pub struct CirclingSample {
    pub time: TimeStamp,
    pub vector: SpeedVector,
}

#[derive(Clone, Copy, Debug)]
pub struct CirclingWindResult {
    pub quality: u32,
    pub wind: SpeedVector,
}

impl CirclingWindResult {
    pub fn quality(q: u32) -> Self {
        Self { quality: q, wind: SpeedVector::zero() }
    }

    pub fn is_valid(&self) -> bool {
        self.quality > 0
    }
}

#[derive(Clone)]
pub struct CirclingWind {
    pub last_track_available: Validity,
    pub last_ground_speed_available: Validity,
    /// we are counting the number of circles, the first onces are probably not very round
    pub circle_count: i32,
    /// active is set to true or false by the slot_newFlightMode slot
    pub active: bool,
    pub current_circle: Angle,
    pub last_track: Angle,
    pub samples: Vec<CirclingSample>,
}

impl CirclingWind {
    /// memset(0)
    pub fn zeroed() -> Self {
        Self {
            last_track_available: Validity::default(),
            last_ground_speed_available: Validity::default(),
            circle_count: 0,
            active: false,
            current_circle: Angle::zero(),
            last_track: Angle::zero(),
            samples: Vec::with_capacity(MAX_SAMPLES),
        }
    }

    pub fn reset(&mut self) {
        self.active = false;
    }

    pub fn new_sample(&mut self, info: &MoreData, circling: &CirclingInfo) -> CirclingWindResult {
        if !circling.circling {
            self.reset();
            return CirclingWindResult::quality(0);
        }

        if !self.active {
            self.active = true;

            // reset the circlecounter for each flightmode change; the
            // important thing to measure is the number of turns in this
            // thermal only.
            self.circle_count = 0;
            self.current_circle = Angle::zero();
            self.last_track_available.clear();
            self.last_ground_speed_available.clear();
            self.samples.clear();
        }

        const THIRTY_S_NS: i64 = 30_000_000_000;
        if self.last_track_available.fix_time_warp(&info.track_available, THIRTY_S_NS)
            || self.last_ground_speed_available.fix_time_warp(&info.ground_speed_available, THIRTY_S_NS)
        {
            // time warp: start from scratch
            self.reset();
        }

        if !info.track_available.modified(&self.last_track_available)
            || !info.ground_speed_available.modified(&self.last_ground_speed_available)
        {
            // no updated GPS fix
            return CirclingWindResult::quality(0);
        }

        let previous_track_available = self.last_track_available.is_valid();
        self.last_track_available = info.track_available;
        self.last_ground_speed_available = info.ground_speed_available;

        // Circle detection
        if previous_track_available {
            self.current_circle += (info.track - self.last_track).as_delta().absolute();
        }

        self.last_track = info.track;

        let full_circle = self.current_circle >= Angle::full_circle();
        if full_circle {
            // full circle made!
            self.current_circle -= Angle::full_circle();
            self.circle_count += 1; // increase the number of circles flown (used to determine the quality)
        }

        if self.samples.len() < MAX_SAMPLES {
            self.samples.push(CirclingSample {
                time: info.clock,
                vector: SpeedVector::new(info.track, info.ground_speed),
            });
        }
        // else: TODO code im Original: too many wind samples

        let mut result = CirclingWindResult::quality(0);
        if full_circle {
            // we have completed a full circle!
            if self.samples.len() < MAX_SAMPLES {
                // calculate the wind for this circle, only if it is valid
                result = self.calc_wind();
            }
            self.samples.clear();
        }

        result
    }

    fn calc_wind(&self) -> CirclingWindResult {
        let s = &self.samples;
        let n = s.len();

        // reject if average time step greater than 2.0 seconds
        // (Division durch size()-1 in double; bei n == 1 ergibt das NaN/Inf wie im Original)
        if (s[n - 1].time - s[0].time) / ((n as u64).wrapping_sub(1) as f64) > 2.0 {
            return CirclingWindResult::quality(0);
        }

        // find average
        let mut av: f64 = 0.0;
        for sample in s.iter() {
            av += sample.vector.norm;
        }
        av /= n as f64;

        // find zero time for times above average
        let mut rthismax: f64 = 0.0;
        let mut rthismin: f64 = 0.0;
        let mut jmax: i32 = -1;
        let mut jmin: i32 = -1;

        for j in 0..n {
            let mut rthisp: f64 = 0.0;

            for i in 1..n {
                let ithis = (i + j) % n;
                let mut idiff = i;
                if idiff > n / 2 {
                    idiff = n - idiff;
                }

                rthisp += s[ithis].vector.norm * (idiff as u32) as f64;
            }

            if rthisp < rthismax || jmax == -1 {
                rthismax = rthisp;
                jmax = j as i32;
            }

            if rthisp > rthismin || jmin == -1 {
                rthismin = rthisp;
                jmin = j as i32;
            }
        }

        // attempt to fit cycloid
        let mag = (s[jmax as usize].vector.norm - s[jmin as usize].vector.norm) / 2.0;
        if mag >= 30.0 {
            // limit to reasonable values (60 knots), reject otherwise
            return CirclingWindResult::quality(0);
        }

        let mut rthis: f64 = 0.0;
        for sample in s.iter() {
            let sc = sample.vector.bearing.sin_cos();
            let mut wx = sc.1;
            let mut wy = sc.0;
            wx = wx * av + mag;
            wy *= av;

            let cmag = wx.hypot(wy) - sample.vector.norm;
            rthis += square(cmag);
        }

        rthis /= n as f64;
        rthis = rthis.sqrt();

        let mut quality: i32;
        if mag > 1.0 {
            quality = 5 - iround(rthis / mag * 3.0);
        } else {
            quality = 5 - iround(rthis);
        }

        if self.circle_count < 3 {
            quality -= 1;
        }

        if self.circle_count < 2 {
            quality -= 1;
        }

        if quality < 1 {
            // measurment quality too low
            return CirclingWindResult::quality(0);
        }

        // 5 is maximum quality, make sure we honour that
        quality = quality.min(5);

        // jmax is the point where most wind samples are below
        let wind = SpeedVector::new(s[jmax as usize].vector.bearing.reciprocal(), mag);
        CirclingWindResult { quality: quality as u32, wind }
    }
}
