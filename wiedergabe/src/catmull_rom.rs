// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! `Replay/CatmullRomInterpolator.hpp`

use basis_core::TimeStamp;
use engine_glide::FloatDuration;
use geo_core::{GeoPoint, GeoVector};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Record {
    pub location: GeoPoint,
    pub gps_altitude: f64,
    pub baro_altitude: f64,
    pub time: TimeStamp,
}

impl Record {
    /// Das C++-Feld ist uninitialisiert; hier Nullen.
    const ZERO: Record = Record {
        location: GeoPoint::zero(),
        gps_altitude: 0.0,
        baro_altitude: 0.0,
        time: TimeStamp::new(0.0),
    };
}

pub struct CatmullRomInterpolator {
    time: FloatDuration,
    num: u32,
    p: [Record; 4],
}

/// `std::max` für TimeStamp: der erste Wert gewinnt bei Gleichheit, ersetzt wird nur bei `a < b`.
fn max_stamp(a: TimeStamp, b: TimeStamp) -> TimeStamp {
    if a < b { b } else { a }
}

impl CatmullRomInterpolator {
    pub fn new(time: FloatDuration) -> Self {
        let mut r = Self { time, num: 0, p: [Record::ZERO; 4] };
        r.reset();
        r
    }

    pub fn reset(&mut self) {
        self.num = 0;
    }

    pub fn update(&mut self, t: TimeStamp, location: GeoPoint, alt: f64, palt: f64) {
        if self.num != 0 && t <= self.p[3].time {
            return;
        }
        if self.num < 4 {
            self.num += 1;
        }
        self.p.copy_within(1..4, 0);
        self.p[3].location = location;
        self.p[3].gps_altitude = alt;
        self.p[3].baro_altitude = palt;
        self.p[3].time = t;
    }

    pub fn ready(&self) -> bool {
        self.num == 4
    }

    pub fn get_vector(&self, time: TimeStamp) -> GeoVector {
        // Der Zweig `p[2].time <= p[1].time` des Originals ist unerreichbar: update() nimmt nur
        // Zeiten > p[3].time an, bereit (num == 4) sind die Zeiten also streng aufsteigend.
        let r0 = self.interpolate(time - 0.05);
        let r1 = self.interpolate(time + 0.05);
        let speed = self.p[1].location.distance_s(&self.p[2].location) / (self.p[2].time - self.p[1].time);
        let bearing = r0.location.bearing(&r1.location);
        GeoVector::new(speed, bearing)
    }

    pub fn interpolate(&self, time: TimeStamp) -> Record {
        let u = self.get_time_fraction(time);
        let t = self.time;
        let u2 = u * u;
        let u3 = u2 * u;
        let c = [
            -t * u3 + 2.0 * t * u2 - t * u,
            (2.0 - t) * u3 + (t - 3.0) * u2 + 1.0,
            (t - 2.0) * u3 + (3.0 - 2.0 * t) * u2 + t * u,
            t * u3 - t * u2,
        ];
        let p = &self.p;
        let lat = |i: usize| p[i].location.latitude;
        let lon = |i: usize| p[i].location.longitude;
        Record {
            location: GeoPoint::new(
                lon(0) * c[0] + lon(1) * c[1] + lon(2) * c[2] + lon(3) * c[3],
                lat(0) * c[0] + lat(1) * c[1] + lat(2) * c[2] + lat(3) * c[3],
            ),
            gps_altitude: p[0].gps_altitude * c[0]
                + p[1].gps_altitude * c[1]
                + p[2].gps_altitude * c[2]
                + p[3].gps_altitude * c[3],
            baro_altitude: p[0].baro_altitude * c[0]
                + p[1].baro_altitude * c[1]
                + p[2].baro_altitude * c[2]
                + p[3].baro_altitude * c[3],
            time,
        }
    }

    pub fn get_min_time(&self) -> TimeStamp {
        self.p[0].time
    }

    pub fn get_max_time(&self) -> TimeStamp {
        // std::max({TimeStamp{}, p0, p1, p2, p3}): linksbündig, Ersatz nur bei a < b
        let mut m = TimeStamp::new(0.0);
        for r in &self.p {
            m = max_stamp(m, r.time);
        }
        m
    }

    pub fn need_data(&self, t_simulation: TimeStamp) -> bool {
        !self.ready() || self.p[2].time <= t_simulation + 0.1
    }

    /// `GetTimeFraction(time, limit_range)`: das Original ruft nur mit `limit_range = false` auf
    /// (`Interpolate`); der Zweig mit Begrenzung auf [0, 1] hat keinen Aufrufer und entfällt.
    fn get_time_fraction(&self, time: TimeStamp) -> f64 {
        (time - self.p[1].time) / (self.p[2].time - self.p[1].time)
    }
}
