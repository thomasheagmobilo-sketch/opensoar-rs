// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use basis_core::TimeStamp;
use math_core::{AvFilter, DiffFilter, Filter, uround};

use crate::stats::DistanceStat;

pub struct IncrementalSpeedComputer {
    av_dist: AvFilter<3>,
    df: DiffFilter,
    v_lpf: Filter,
    is_positive: bool,
    last_time: TimeStamp,
}

impl IncrementalSpeedComputer {
    pub fn new(is_positive: bool) -> Self {
        Self {
            av_dist: AvFilter::new(),
            df: DiffFilter::with_default(0.0),
            v_lpf: Filter::with_params(400.0 / 3.0, false),
            is_positive,
            last_time: TimeStamp::undefined(),
        }
    }

    pub fn compute(&mut self, data: &mut DistanceStat, time: TimeStamp) {
        if !data.is_defined()
            || !time.is_defined()
            || (self.last_time.is_defined()
                && (time < self.last_time || time > self.last_time + 60.0))
        {
            self.reset(data);
            return;
        }

        if !self.last_time.is_defined() {
            self.last_time = time;
            return;
        }

        let dt = time - self.last_time;
        let seconds = uround(dt);
        if seconds == 0 {
            return;
        }

        if !self.av_dist.update(data.distance) {
            return;
        }

        let d_av = self.av_dist.average();
        self.av_dist.reset();

        let mut v_f = 0.0;
        for _ in 0..seconds {
            let v = self.df.update(d_av);
            v_f = self.v_lpf.update(v);
        }

        self.last_time += seconds as f64;
        data.speed_incremental = if self.is_positive { -v_f } else { v_f };
    }

    pub fn reset(&mut self, data: &mut DistanceStat) {
        let distance = if data.is_defined() {
            data.get_distance()
        } else {
            0.0
        };
        let speed = if data.is_defined() {
            data.get_speed()
        } else {
            0.0
        };
        let sign = if self.is_positive { -1.0 } else { 1.0 };

        self.df.reset(distance, sign * speed);
        self.v_lpf.reset(sign * speed);
        data.speed_incremental = 0.0;
        self.av_dist.reset();
        self.last_time = TimeStamp::undefined();
    }


}

