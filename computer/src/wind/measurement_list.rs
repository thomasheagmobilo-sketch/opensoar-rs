// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Computer/Wind/MeasurementList.{hpp,cpp}

use basis_core::TimeStamp;
use geo_core::SpeedVector;
use math_core::{square, uround, Vector};

/// StaticArray<WindMeasurement, 200>
pub const MAX_MEASUREMENTS: usize = 200;

#[derive(Clone, Copy, Debug)]
pub struct WindMeasurement {
    /// Wind speed vector
    pub vector: Vector,
    pub quality: u32,
    pub time: TimeStamp,
    /// Altitude of fix
    pub altitude: f64,
}

impl WindMeasurement {
    pub fn zeroed() -> Self {
        Self { vector: Vector::new(0.0, 0.0), quality: 0, time: TimeStamp::new(0.0), altitude: 0.0 }
    }

    /// `600 * (6 - quality) + (_time - time).count()` in unsigned-Arithmetik:
    /// 6 - quality wrappt bei quality > 6, die Summe wird nach double gebildet und dann nach unsigned gewandelt.
    pub fn score(&self, time: TimeStamp) -> u32 {
        let a: u32 = 600u32.wrapping_mul(6u32.wrapping_sub(self.quality));
        let d: f64 = time - self.time;
        double_to_unsigned(a as f64 + d)
    }
}

/// Umwandlung double -> unsigned wie auf arm64 (ARM: saturierend, NaN -> 0). Für Werte im Bereich 0..2^32 identisch zu x86.
fn double_to_unsigned(x: f64) -> u32 {
    if x.is_nan() || x <= 0.0 {
        0
    } else if x >= 4294967295.0 {
        u32::MAX
    } else {
        x as u32
    }
}

#[derive(Clone)]
pub struct WindMeasurementList {
    pub measurements: Vec<WindMeasurement>,
}

impl WindMeasurementList {
    pub fn new() -> Self {
        Self { measurements: Vec::with_capacity(MAX_MEASUREMENTS) }
    }

    pub fn get_wind(&self, now: TimeStamp, alt: f64) -> (Vector, bool) {
        // relative weight for each factor
        const REL_FACTOR_QUALITY: u32 = 100;
        const REL_FACTOR_ALTITUDE: u32 = 100;
        const REL_FACTOR_TIME: u32 = 200;

        const ALT_RANGE: u32 = 1000;
        const TIME_RANGE: f64 = 3600.0;

        const K: f64 = 0.0025;

        let mut total_quality: u32 = 0;
        let mut result = Vector::new(0.0, 0.0);
        let mut found = false;

        let mut override_time = 1.1;
        let mut overridden = false;

        for m in self.measurements.iter() {
            if now < m.time {
                // time warp - usually, this shouldn't happen
                continue;
            }

            let timediff = (now - m.time) / TIME_RANGE;
            if timediff >= 1.0 {
                continue;
            }

            let altdiff = (alt - m.altitude).abs() / ALT_RANGE as f64;
            if altdiff >= 1.0 {
                continue;
            }

            // measurement quality
            let q_quality: u32 = m.quality.min(5) * REL_FACTOR_QUALITY / 5;

            // factor in altitude difference between current altitude and measurement
            let a_quality: u32 = uround(((2.0 / (square(altdiff) + 1.0)) - 1.0) * REL_FACTOR_ALTITUDE as f64);

            // factor in timedifference. Maximum difference is 1 hours.
            let t_quality: u32 = uround(K * (1.0 - timediff) / (square(timediff) + K) * REL_FACTOR_TIME as f64);

            if m.quality == 6 {
                if timediff < override_time {
                    // over-ride happened, so re-set accumulator
                    override_time = timediff;
                    total_quality = 0;
                    result.x = 0.0;
                    result.y = 0.0;
                    overridden = true;
                } else {
                    // this isn't the latest over-ride or obtained fix, so ignore
                    continue;
                }
            } else if timediff < override_time {
                // a more recent fix was obtained than the over-ride
                override_time = timediff;
                if overridden {
                    overridden = false;
                    total_quality = 0;
                    result.x = 0.0;
                    result.y = 0.0;
                }
            }

            let quality: u32 = q_quality.wrapping_mul(a_quality.wrapping_mul(t_quality));
            result.x += m.vector.x * quality as f64;
            result.y += m.vector.y * quality as f64;
            total_quality = total_quality.wrapping_add(quality);
        }

        if total_quality > 0 {
            found = true;
            // (int)total_quality: Umwandlung unsigned -> int (modulo 2^32, wie auf allen Zielplattformen)
            let tq = total_quality as i32 as f64;
            result = Vector::new(result.x / tq, result.y / tq);
        }

        (result, found)
    }

    pub fn add_measurement(&mut self, time: TimeStamp, vector: SpeedVector, alt: f64, quality: u32) {
        let m = WindMeasurement { vector: Vector::from_bearing_norm(vector.bearing, vector.norm), quality, time, altitude: alt };
        if self.measurements.len() >= MAX_MEASUREMENTS {
            let i = self.get_least_important_item(time);
            self.measurements[i] = m;
        } else {
            self.measurements.push(m);
        }
    }

    pub fn get_least_important_item(&self, now: TimeStamp) -> usize {
        let mut maxscore: u32 = 0;
        let mut founditem = self.measurements.len() - 1;
        let mut i = founditem as i64;
        while i >= 0 {
            let score = self.measurements[i as usize].score(now);
            if score > maxscore {
                maxscore = score;
                founditem = i as usize;
            }
            i -= 1;
        }
        founditem
    }

    pub fn reset(&mut self) {
        self.measurements.clear();
    }
}

impl Default for WindMeasurementList {
    fn default() -> Self {
        Self::new()
    }
}
