// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Gemeinsame Hilfen der Differenztest-Treiber k3_replay und k3_demo (Hex-Doubles lesen, Dumps).
#![allow(dead_code)]

use basis_core::TimeStamp;
use engine_glide::AircraftState;
use engine_task::waypoint::{Waypoint, WaypointPtr};
use engine_task::waypoint_source::WaypointSource;
use geo_core::GeoPoint;
use math_core::Angle;
use nmea::info::NmeaInfo;
use nmea::validity::Validity;

pub struct Args<'a> {
    pub it: std::str::SplitWhitespace<'a>,
}

impl<'a> Args<'a> {
    pub fn raw(&mut self) -> &'a str {
        self.it.next().unwrap()
    }
    pub fn n(&mut self) -> f64 {
        f64::from_bits(u64::from_str_radix(self.raw(), 16).unwrap())
    }
    pub fn a(&mut self) -> Angle {
        Angle::native(self.n())
    }
    pub fn ll(&mut self) -> i64 {
        self.raw().parse().unwrap()
    }
    pub fn u(&mut self) -> u32 {
        self.raw().parse().unwrap()
    }
    pub fn b(&mut self) -> bool {
        self.ll() != 0
    }
    pub fn gp(&mut self) -> GeoPoint {
        GeoPoint::new(self.a(), self.a())
    }
}

pub fn unhex(h: &str) -> Vec<u8> {
    if h == "-" {
        return Vec::new();
    }
    (0..h.len() / 2).map(|i| u8::from_str_radix(&h[2 * i..2 * i + 2], 16).unwrap()).collect()
}

pub fn d(o: &mut String, x: f64) {
    o.push_str(&format!("{:016x}", x.to_bits()));
}
pub fn sp(o: &mut String) {
    o.push(' ');
}
pub fn bo(o: &mut String, x: bool) {
    o.push(if x { '1' } else { '0' });
}
pub fn pr(o: &mut String, p: GeoPoint) {
    d(o, p.longitude.native_value());
    sp(o);
    d(o, p.latitude.native_value());
}
pub fn dv(o: &mut String, v: &Validity) {
    o.push_str(&(v.last as u64).to_string());
}
pub fn dt(o: &mut String, t: TimeStamp) {
    d(o, t.value);
}
pub fn num<T: std::fmt::Display>(o: &mut String, x: T) {
    o.push_str(&x.to_string());
}

pub fn di(o: &mut String, i: &NmeaInfo) {
    // Reset() setzt clock im Original auf steady_clock::now(): nur ausgeben, wenn alive gesetzt ist
    if i.alive.is_valid() {
        dt(o, i.clock);
    } else {
        dt(o, TimeStamp::new(0.0));
    }
    sp(o);
    dv(o, &i.alive);
    sp(o);
    bo(o, i.gps.real);
    bo(o, i.gps.replay);
    bo(o, i.gps.simulator);
    sp(o);
    num(o, i.gps.fix_quality as u32);
    sp(o);
    dv(o, &i.gps.fix_quality_available);
    sp(o);
    num(o, i.gps.satellites_used);
    sp(o);
    dv(o, &i.gps.satellites_used_available);
    sp(o);
    dv(o, &i.location_available);
    sp(o);
    pr(o, i.location);
    sp(o);
    dv(o, &i.track_available);
    sp(o);
    d(o, i.track.native_value());
    sp(o);
    dv(o, &i.ground_speed_available);
    sp(o);
    d(o, i.ground_speed);
    sp(o);
    dv(o, &i.airspeed_available);
    sp(o);
    d(o, i.true_airspeed);
    sp(o);
    d(o, i.indicated_airspeed);
    sp(o);
    bo(o, i.airspeed_real);
    sp(o);
    dv(o, &i.gps_altitude_available);
    sp(o);
    d(o, i.gps_altitude);
    sp(o);
    dv(o, &i.baro_altitude_available);
    sp(o);
    d(o, i.baro_altitude);
    sp(o);
    dv(o, &i.pressure_altitude_available);
    sp(o);
    d(o, i.pressure_altitude);
    sp(o);
    dv(o, &i.time_available);
    sp(o);
    dt(o, i.time);
    sp(o);
    num(o, i.date_time_utc.date.year);
    sp(o);
    num(o, i.date_time_utc.date.month);
    sp(o);
    num(o, i.date_time_utc.date.day);
    sp(o);
    num(o, i.date_time_utc.time.hour);
    sp(o);
    num(o, i.date_time_utc.time.minute);
    sp(o);
    num(o, i.date_time_utc.time.second);
    sp(o);
    dv(o, &i.engine_noise_level_available);
    sp(o);
    num(o, i.engine_noise_level);
    sp(o);
    dv(o, &i.engine.revolutions_per_second_available);
    sp(o);
    d(o, i.engine.revolutions_per_second as f64);
    sp(o);
    dv(o, &i.total_energy_vario_available);
    sp(o);
    d(o, i.total_energy_vario);
    sp(o);
    dv(o, &i.netto_vario_available);
    sp(o);
    d(o, i.netto_vario);
    sp(o);
    dv(o, &i.noncomp_vario_available);
    sp(o);
    d(o, i.noncomp_vario);
}

pub fn da(o: &mut String, s: &AircraftState) {
    dt(o, s.time);
    sp(o);
    pr(o, s.location);
    sp(o);
    d(o, s.altitude);
    sp(o);
    d(o, s.ground_speed);
    sp(o);
    d(o, s.true_airspeed);
    sp(o);
    d(o, s.vario);
    sp(o);
    d(o, s.track.native_value());
    sp(o);
    d(o, s.wind.norm);
    sp(o);
    d(o, s.wind.bearing.native_value());
    sp(o);
    bo(o, s.flying);
    sp(o);
    d(o, s.g_load);
}


pub struct EmptyWps;
impl WaypointSource for EmptyWps {
    fn get_nearest_landable(&self, _loc: &GeoPoint, _range: f64) -> Option<WaypointPtr> {
        None
    }
    fn visit_within_range(&self, _loc: &GeoPoint, _range: f64, _visitor: &mut dyn FnMut(&WaypointPtr)) {}
    fn get_home(&self) -> Option<WaypointPtr> {
        None
    }
    fn generate_takeoff_point(&self, loc: &GeoPoint, _terrain_alt: f64) -> Waypoint {
        Waypoint::new(*loc)
    }
    fn check_exists_or_append(&self, wp: WaypointPtr) -> WaypointPtr {
        wp
    }
}
