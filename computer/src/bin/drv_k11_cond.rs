// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber k11_cond: Spiegel von vergleich/drv_k11_cond.cpp (ConditionMonitors; Fall "mon").
#[path = "k1_gemein/mod.rs"]
mod g;

use basis_core::{BrokenDate, BrokenDateTime, BrokenTime, TimeStamp};
use computer::condition_monitor::ConditionMonitors;
use computer::events::Event;
use computer::settings::ComputerSettings;
use computer::state::{DerivedInfo, MoreData};
use engine_glide::glide_solvers::Validity;
use engine_task::task_type::TaskType;
use geo_core::{GeoPoint, SpeedVector};
use math_core::Angle;
use basis_core::time::rough_time::RoughTimeDelta;
use computer::condition_monitor::airspace_enter::MoreConditionMonitors;
use computer::state::AirspaceWarningsInfo;
use computer::warning_computer::WarningComputer;
use engine_airspace::abstract_airspace::AbstractAirspace;
use engine_airspace::airspace::AirspacePtr;
use engine_airspace::altitude::AirspaceAltitude;
use engine_airspace::class::AirspaceClass;
use engine_airspace::{AirspaceActivity, Airspaces};
use engine_glide::GlidePolar;
use geo_core::AltitudeReference;
use basis_core::AtmosphericPressure;
use std::cell::RefCell;
use std::rc::Rc;
use std::io::{self, BufRead, Write};

fn flush(o: &mut String, ev: &mut Vec<Event>) {
    g::i(o, ev.len() as i64);
    for e in ev.iter() {
        g::i(o, i64::from(e.code()));
    }
    ev.clear();
}

fn mon_case(it: &mut std::str::SplitWhitespace, o: &mut String) {
    let n: u32 = it.next().unwrap().parse().unwrap();
    let mut mons = ConditionMonitors::default();
    let mut basic = MoreData::zeroed();
    basic.reset();
    let mut calc = DerivedInfo::zeroed();
    calc.reset();
    let mut cs = ComputerSettings::zeroed();
    let mut ev: Vec<Event> = Vec::new();
    for _ in 0..n {
        let mut t: Vec<&str> = Vec::new();
        for _ in 0..2 {
            t.push(it.next().unwrap());
        }
        let bits: u32 = it.next().unwrap().parse().unwrap();
        for _ in 0..2 {
            t.push(it.next().unwrap());
        }
        let val: i32 = it.next().unwrap().parse().unwrap();
        for _ in 0..5 {
            t.push(it.next().unwrap());
        }
        let yy: u32 = it.next().unwrap().parse().unwrap();
        let mo: u32 = it.next().unwrap().parse().unwrap();
        let dd: u32 = it.next().unwrap().parse().unwrap();
        let hh: u32 = it.next().unwrap().parse().unwrap();
        let mi: u32 = it.next().unwrap().parse().unwrap();
        let ss: u32 = it.next().unwrap().parse().unwrap();
        let utc: i32 = it.next().unwrap().parse().unwrap();
        for _ in 0..2 {
            t.push(it.next().unwrap());
        }
        // t: 0 time, 1 clock, 2 alt_diff, 3 time_elapsed, 4 height_climb, 5 wb, 6 wn, 7 lat, 8 lon, 9 trem, 10 aatr
        let bit = |b: u32| (bits >> b) & 1 != 0;
        basic.clock = TimeStamp::new(g::h2d(t[1]));
        basic.time = TimeStamp::new(g::h2d(t[0]));
        if bit(4) {
            let ck = basic.clock;
            basic.time_available.update(ck);
        } else {
            basic.time_available.clear();
        }
        basic.location = g::geo(g::h2d(t[7]), g::h2d(t[8]));
        if bit(3) {
            let ck = basic.clock;
            basic.location_available.update(ck);
        } else {
            basic.location_available.clear();
        }
        basic.date_time_utc = BrokenDateTime::from_date_time(BrokenDate::new(yy, mo, dd), BrokenTime::new(hh, mi, ss));
        basic.gps.real = bit(5);
        calc.flight.flying = bit(0);
        calc.task_stats.task_valid = bit(1);
        {
            let res = &mut calc.task_stats.total.solution_remaining;
            res.altitude_difference = g::h2d(t[2]);
            res.time_elapsed = g::h2d(t[3]);
            res.validity = match val {
                0 => Validity::OK,
                1 => Validity::WIND_EXCESSIVE,
                2 => Validity::MACCREADY_INSUFFICIENT,
                _ => Validity::NO_SOLUTION,
            };
            res.height_climb = g::h2d(t[4]);
        }
        calc.wind = SpeedVector::new(Angle::degrees(g::h2d(t[5])), g::h2d(t[6]));
        if bit(2) {
            calc.wind_available.update(basic.clock);
        } else {
            calc.wind_available.clear();
        }
        calc.terrain.terrain_warning_location = if bit(6) { g::geo(10.0, 20.0) } else { GeoPoint::invalid() };
        calc.common_stats.task_type = if bit(7) { TaskType::ORDERED } else { TaskType::NONE };
        calc.ordered_task_stats.task_valid = bit(8);
        calc.ordered_task_stats.has_targets = bit(9);
        calc.ordered_task_stats.start.time = if bit(10) { TimeStamp::new(1.0) } else { TimeStamp::undefined() };
        calc.common_stats.active_has_next = bit(11);
        calc.ordered_task_stats.task_finished = bit(12);
        calc.common_stats.landable_reachable = bit(13);
        calc.ordered_task_stats.total.time_remaining_now = g::h2d(t[9]);
        calc.common_stats.aat_time_remaining = g::h2d(t[10]);
        cs.utc_offset = RoughTimeDelta::from_minutes(utc);
        mons.update(&basic, &calc, &cs, &mut ev);
        o.push(';');
        flush(o, &mut ev);
        g::d(o, mons.finalglide.tad);
        g::d(o, mons.finalglide.last_tad);
        g::d(o, mons.finalglide.times.interval_notification);
        g::d(o, mons.wind.last_wind.norm);
        g::ang(o, mons.wind.last_wind.bearing);
        g::i(o, i64::from(mons.landablereachable.last_reachable));
        g::ts(o, mons.wind.times.last_time_notification);
        g::ts(o, mons.wind.times.last_time_check);
        g::ts(o, mons.finalglide.times.last_time_notification);
        g::ts(o, mons.sunset.times.last_time_notification);
        g::ts(o, mons.aattime.times.last_time_notification);
    }
}

/// Fall "luft": Format siehe vergleich/drv_k11_cond.cpp.
fn luft_case(it: &mut std::str::SplitWhitespace, o: &mut String) {
    let nas: u32 = it.next().unwrap().parse().unwrap();
    let mut as_ = Airspaces::new();
    let mut pool: Vec<AirspacePtr> = Vec::new();
    for _ in 0..nas {
        let _id: i32 = it.next().unwrap().parse().unwrap();
        let lon = g::h2d(it.next().unwrap());
        let lat = g::h2d(it.next().unwrap());
        let r = g::h2d(it.next().unwrap());
        let alt = |it: &mut std::str::SplitWhitespace| {
            let rf: i32 = it.next().unwrap().parse().unwrap();
            let a = g::h2d(it.next().unwrap());
            let f = g::h2d(it.next().unwrap());
            AirspaceAltitude {
                reference: match rf {
                    0 => AltitudeReference::AGL,
                    1 => AltitudeReference::MSL,
                    _ => AltitudeReference::STD,
                },
                altitude: a,
                flight_level: f,
                altitude_above_terrain: 0.0,
            }
        };
        let base = alt(it);
        let top = alt(it);
        let cls: u8 = it.next().unwrap().parse().unwrap();
        let days: i32 = it.next().unwrap().parse().unwrap();
        let mut p = AbstractAirspace::new_circle(GeoPoint::new(Angle::native(lon), Angle::native(lat)), r);
        p.set_properties("a".to_string(), AirspaceClass::from_u8(cls).unwrap(), AirspaceClass::from_u8(cls).unwrap(), base, top);
        let mut act = AirspaceActivity::new();
        if days == 100 {
            act.set_weekdays();
        } else if days == 101 {
            act.set_weekend();
        } else {
            act = AirspaceActivity::from_day_of_week(days as i8);
        }
        p.set_days(act);
        let ptr: AirspacePtr = Rc::new(RefCell::new(p));
        as_.add(ptr.clone());
        pool.push(ptr);
    }
    as_.optimise();
    let wt: u32 = it.next().unwrap().parse().unwrap();
    let at: u32 = it.next().unwrap().parse().unwrap();
    let margin: u32 = it.next().unwrap().parse().unwrap();
    let enable: i32 = it.next().unwrap().parse().unwrap();
    let mc = g::h2d(it.next().unwrap());
    let n: u32 = it.next().unwrap().parse().unwrap();
    let mut cs = ComputerSettings::zeroed();
    cs.airspace.enable_warnings = enable != 0;
    cs.airspace.warnings.warning_time = wt;
    cs.airspace.warnings.acknowledgement_time = at;
    cs.airspace.warnings.altitude_warning_margin = margin;
    for k in 0..cs.airspace.warnings.class_warnings.len() {
        cs.airspace.warnings.class_warnings[k] = true;
    }
    cs.polar.glide_polar_task = GlidePolar::new(mc, 1.0, 0.0);
    let mut basic = MoreData::zeroed();
    basic.reset();
    let mut calc = DerivedInfo::zeroed();
    calc.reset();
    let mut wi = AirspaceWarningsInfo { latest: nmea::validity::Validity::default() };
    let mut wc = WarningComputer::new(&cs.airspace.warnings, &as_);
    let mut mm = MoreConditionMonitors::default();
    let mut ev: Vec<Event> = Vec::new();
    for _ in 0..n {
        let t0 = g::h2d(it.next().unwrap());
        let t1 = g::h2d(it.next().unwrap());
        let la = g::h2d(it.next().unwrap());
        let lo = g::h2d(it.next().unwrap());
        let na = g::h2d(it.next().unwrap());
        let qn = g::h2d(it.next().unwrap());
        let bits: u32 = it.next().unwrap().parse().unwrap();
        let dow: i8 = it.next().unwrap().parse().unwrap();
        let gs = g::h2d(it.next().unwrap());
        let tr = g::h2d(it.next().unwrap());
        let ackid: i32 = it.next().unwrap().parse().unwrap();
        basic.time = TimeStamp::new(t0);
        basic.clock = TimeStamp::new(t1);
        let ck = basic.clock;
        if bits & 1 != 0 {
            basic.time_available.update(ck);
        } else {
            basic.time_available.clear();
        }
        basic.location = g::geo(la, lo);
        if bits & 2 != 0 {
            basic.location_available.update(ck);
        } else {
            basic.location_available.clear();
        }
        basic.nav_altitude = na;
        if bits & 4 != 0 {
            basic.gps_altitude_available.update(ck);
        } else {
            basic.gps_altitude_available.clear();
        }
        basic.ground_speed = gs;
        basic.track = Angle::native(tr);
        cs.pressure = AtmosphericPressure::hecto_pascal(qn);
        calc.date_time_local.date.day_of_week = dow;
        calc.circling_info.circling = (bits >> 3) & 1 != 0;
        calc.flight.flying = (bits >> 4) & 1 != 0;
        calc.terrain.terrain_valid = (bits >> 9) & 1 != 0;
        calc.terrain.altitude_agl = basic.nav_altitude - 150.0;
        basic.acceleration.available = (bits >> 10) & 1 != 0;
        basic.acceleration.g_load = 1.5;
        if (bits >> 5) & 1 != 0 {
            wc.reset();
        }
        if ackid >= 0 && (ackid as usize) < pool.len() {
            if (bits >> 6) & 1 != 0 {
                wc.get_manager_mut().acknowledge(&pool[ackid as usize]);
            }
            if (bits >> 8) & 1 != 0 {
                wc.get_manager_mut().acknowledge_day(&pool[ackid as usize], true);
            }
        }
        if (bits >> 7) & 1 != 0 {
            wc.get_manager_mut().acknowledge_all();
        }
        wc.update(&cs, &basic, &calc, &mut wi);
        mm.update(&basic, &calc, &cs, wc.get_manager(), &mut ev);
        o.push(';');
        flush(o, &mut ev);
        let m = wc.get_manager();
        g::i(o, i64::from(m.get_serial().value()));
        g::i(o, i64::from(m.empty()));
        g::i(o, m.size() as i64);
        for w in m.iter() {
            let a = w.get_airspace_ptr();
            for (q, p) in pool.iter().enumerate() {
                if Rc::ptr_eq(p, &a) {
                    g::i(o, q as i64);
                }
            }
            g::i(o, w.get_warning_state() as i64);
            g::i(o, i64::from(w.is_inside()));
            g::i(o, i64::from(w.is_active()));
        }
        g::val(o, &wi.latest);
    }
}

fn main() {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let mut it = line.split_whitespace();
        let typ = it.next().unwrap_or("");
        let mut o = String::new();
        if typ == "mon" {
            mon_case(&mut it, &mut o);
        } else if typ == "luft" {
            luft_case(&mut it, &mut o);
        }
        writeln!(out, "{}", o).unwrap();
    }
}
