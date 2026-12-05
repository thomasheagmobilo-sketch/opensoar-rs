// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Gemeinsame Hilfen der k1-Treiber; Spiegel von vergleich/k1_common.hpp (Format siehe dort).
#![allow(dead_code)]

use basis_core::{AtmosphericPressure, Temperature, TimeStamp};
use computer::state::MoreData;
use geo_core::GeoPoint;
use math_core::Angle;
use nmea::validity::Validity;

pub fn h2d(s: &str) -> f64 {
    if s == "nan" {
        return f64::NAN;
    }
    f64::from_bits(u64::from_str_radix(s, 16).unwrap())
}

pub fn d(o: &mut String, x: f64) {
    if x.is_nan() {
        o.push_str(" nan");
        return;
    }
    o.push_str(&format!(" {:016x}", x.to_bits()));
}

pub fn i(o: &mut String, v: i64) {
    o.push_str(&format!(" {}", v));
}

pub fn loc(o: &mut String, g: &GeoPoint) {
    d(o, g.longitude.native_value());
    d(o, g.latitude.native_value());
}

pub fn ang(o: &mut String, a: Angle) {
    d(o, a.native_value());
}

pub fn ts(o: &mut String, t: TimeStamp) {
    d(o, t.to_duration());
}

pub fn val(o: &mut String, v: &Validity) {
    i(o, v.to_integer() as i64);
}

pub fn mix(h: u64, x: f64) -> u64 {
    (h ^ x.to_bits()).wrapping_mul(1099511628211).wrapping_add(0x9e3779b97f4a7c15)
}

pub struct Step {
    pub c: [f64; 19],
    pub f: u32,
    pub e: [f64; 8],
    pub f2: u32,
}

pub fn read_step(it: &mut std::str::SplitWhitespace) -> Step {
    let mut c = [0.0; 19];
    for x in c.iter_mut() {
        *x = h2d(it.next().unwrap());
    }
    let f: u32 = it.next().unwrap().parse().unwrap();
    let mut e = [0.0; 8];
    for x in e.iter_mut() {
        *x = h2d(it.next().unwrap());
    }
    let f2: u32 = it.next().unwrap().parse().unwrap();
    Step { c, f, e, f2 }
}

pub fn geo(lat_deg: f64, lon_deg: f64) -> GeoPoint {
    GeoPoint::new(Angle::degrees(lon_deg), Angle::degrees(lat_deg))
}

/// wendet einen Schritt auf basic an (Validity-Update mit basic.clock, sonst Clear)
pub fn apply(b: &mut MoreData, s: &Step) {
    b.clock = TimeStamp::new(s.c[1]);
    let clock = b.clock;
    let v = |v: &mut Validity, bit: u32| {
        if (s.f >> bit) & 1 != 0 {
            v.update(clock);
        } else {
            v.clear();
        }
    };
    b.time = TimeStamp::new(s.c[0]);
    v(&mut b.time_available, 0);
    b.location = geo(s.c[2], s.c[3]);
    v(&mut b.location_available, 1);
    b.gps_altitude = s.c[4];
    v(&mut b.gps_altitude_available, 2);
    b.baro_altitude = s.c[5];
    v(&mut b.baro_altitude_available, 3);
    b.ground_speed = s.c[9];
    v(&mut b.ground_speed_available, 4);
    b.track = Angle::degrees(s.c[10]);
    v(&mut b.track_available, 5);
    b.true_airspeed = s.c[11];
    b.indicated_airspeed = s.c[12];
    v(&mut b.airspeed_available, 6);
    b.attitude.heading = Angle::degrees(s.c[13]);
    v(&mut b.attitude.heading_available, 7);
    b.attitude.bank_angle = Angle::degrees(s.c[14]);
    v(&mut b.attitude.bank_angle_available, 8);
    b.total_energy_vario = s.c[6];
    v(&mut b.total_energy_vario_available, 9);
    b.netto_vario = s.c[7];
    v(&mut b.netto_vario_available, 10);
    b.static_pressure = AtmosphericPressure::hecto_pascal(s.c[15]);
    v(&mut b.static_pressure_available, 11);
    b.temperature = Temperature::from_kelvin(s.c[16]);
    b.temperature_available = (s.f >> 12) & 1 != 0;
    b.humidity = s.c[17];
    b.humidity_available = (s.f >> 13) & 1 != 0;
    b.brutto_vario = s.c[8];
    v(&mut b.brutto_vario_available, 14);
    v(&mut b.gps_vario_available, 15);
    b.nav_altitude = s.c[18];
    b.airspeed_real = (s.f >> 17) & 1 != 0;
    b.baro_altitude_weak = (s.f >> 18) & 1 != 0;
}
