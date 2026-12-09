// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber k11_stats: Spiegel von vergleich/drv_k11_stats.cpp (StatsComputer/FlightStatistics; LogComputer).
#[path = "k1_gemein/mod.rs"]
mod g;

use basis_core::TimeStamp;
use computer::events::Event;
use computer::flight_statistics::FlightStatistics;
use computer::log_computer::LogComputer;
use computer::state::{CirclingMode, DerivedInfo, MoreData};
use computer::stats_computer::StatsComputer;
use fluglogger::settings::LoggerSettings;
use math_core::{ConvexFilter, LeastSquares};
use std::io::{self, BufRead, Write};

fn ls_dump(o: &mut String, l: &LeastSquares) {
    g::i(o, l.get_count() as i64);
    if !l.is_empty() {
        g::d(o, l.get_min_y());
        g::d(o, l.get_max_y());
        g::d(o, l.get_average_y());
    }
    if l.get_count() > 1 {
        g::d(o, l.get_var_y());
    }
}

fn cf_dump(o: &mut String, c: &ConvexFilter) {
    g::i(o, i64::from(c.is_empty()));
    g::i(o, i64::from(c.has_result()));
    if !c.is_empty() {
        g::d(o, c.get_last_y());
        g::d(o, c.get_min_y());
        g::d(o, c.get_max_y());
        g::d(o, c.get_average_y());
    }
    // C++: c.GetCount() > 1 (Zähler des inneren LeastSquares)
    if c.get_count() > 1 {
        g::d(o, c.get_var_y());
    }
}

fn ts_or_undef(undef: bool, h: &str) -> TimeStamp {
    if undef { TimeStamp::undefined() } else { TimeStamp::new(g::h2d(h)) }
}

fn stats_case(it: &mut std::str::SplitWhitespace, o: &mut String) {
    let n: u32 = it.next().unwrap().parse().unwrap();
    let mut sc = StatsComputer::default();
    let mut basic = MoreData::zeroed();
    basic.reset();
    let mut calc = DerivedInfo::zeroed();
    calc.reset();
    sc.reset_flight(true);
    for _ in 0..n {
        let op: u32 = it.next().unwrap().parse().unwrap();
        let mut t: Vec<&str> = Vec::new();
        for _ in 0..4 {
            t.push(it.next().unwrap());
        }
        let bits: u32 = it.next().unwrap().parse().unwrap();
        for _ in 0..6 {
            t.push(it.next().unwrap());
        }
        let mode: u32 = it.next().unwrap().parse().unwrap();
        for _ in 0..9 {
            t.push(it.next().unwrap());
        }
        // t: 0 time 1 clock 2 lat 3 lon 4 navalt 5 ftime 6 takeoff 7 tterr 8 varavg 9 islow
        //    10 cst 11 crst 12 lts 13 lte 14 dur 15 gain 16 salt 17 lift 18 mc
        let bit = |b: u32| (bits >> b) & 1 != 0;
        basic.time = TimeStamp::new(g::h2d(t[0]));
        basic.clock = TimeStamp::new(g::h2d(t[1]));
        basic.location = g::geo(g::h2d(t[2]), g::h2d(t[3]));
        let ck = basic.clock;
        if bit(3) {
            basic.location_available.update(ck);
        } else {
            basic.location_available.clear();
        }
        if bit(4) {
            basic.baro_altitude_available.update(ck);
        } else {
            basic.baro_altitude_available.clear();
        }
        if bit(5) {
            basic.gps_altitude_available.update(ck);
        } else {
            basic.gps_altitude_available.clear();
        }
        basic.nav_altitude = g::h2d(t[4]);
        calc.flight.flying = bit(0);
        calc.task_stats.task_valid = bit(1);
        calc.task_stats.flight_mode_final_glide = bit(2);
        calc.flight.flight_time = g::h2d(t[5]);
        calc.flight.takeoff_time = ts_or_undef(bit(11), t[6]);
        calc.terrain.terrain_altitude = g::h2d(t[7]);
        calc.vario.average = g::h2d(t[8]);
        calc.task_stats.inst_speed_slow = g::h2d(t[9]);
        calc.circling_info.turn_mode = match mode {
            0 => CirclingMode::Cruise,
            1 => CirclingMode::PossibleClimb,
            2 => CirclingMode::Climb,
            _ => CirclingMode::PossibleCruise,
        };
        calc.circling_info.circling = bit(6);
        calc.circling_info.climb_start_time = ts_or_undef(bit(7), t[10]);
        calc.circling_info.cruise_start_time = ts_or_undef(bit(8), t[11]);
        {
            let lt = &mut calc.climb.last_thermal;
            lt.start_time = ts_or_undef(bit(9), t[12]);
            lt.end_time = ts_or_undef(bit(10), t[13]);
            lt.duration = g::h2d(t[14]);
            lt.gain = g::h2d(t[15]);
            lt.start_altitude = g::h2d(t[16]);
            lt.lift_rate = g::h2d(t[17]);
        }
        let mc = g::h2d(t[18]);
        let mut ret: i64 = -1;
        match op {
            0 => ret = i64::from(sc.do_logging(&basic, &calc)),
            1 => sc.process_climb_events(&calc),
            2 => sc.reset_flight(false),
            3 => sc.reset_flight(true),
            4 => sc.start_task(&basic),
            _ => {
                ret = i64::from(sc.do_logging(&basic, &calc));
                sc.process_climb_events(&calc);
            }
        }
        let _ = sc.get_flight_stats_mut();
        let fs: &FlightStatistics = sc.get_flight_stats();
        o.push(';');
        g::i(o, ret);
        ls_dump(o, &fs.thermal_average);
        ls_dump(o, &fs.altitude);
        ls_dump(o, &fs.task_speed);
        ls_dump(o, &fs.altitude_terrain);
        cf_dump(o, &fs.altitude_base);
        cf_dump(o, &fs.altitude_ceiling);
        g::d(o, fs.get_min_working_height());
        g::d(o, fs.get_max_working_height());
        g::d(o, fs.get_vario_scale_positive());
        g::d(o, fs.get_vario_scale_negative());
        g::d(o, fs.average_thermal_adjusted(mc, bit(6)));
        g::d(o, fs.vario_circling_histogram.get_percentile(0.5));
        g::d(o, fs.vario_cruise_histogram.get_percentile(0.5));
        g::loc(o, &sc.last_location);
        g::ts(o, sc.last_climb_start_time);
        g::ts(o, sc.last_cruise_start_time);
        g::ts(o, sc.last_thermal_end_time);
    }
}

fn flush(o: &mut String, ev: &mut Vec<Event>) {
    g::i(o, ev.len() as i64);
    for e in ev.iter() {
        g::i(o, i64::from(e.code()));
    }
    ev.clear();
}

fn log_case(it: &mut std::str::SplitWhitespace, o: &mut String) {
    let has: u32 = it.next().unwrap().parse().unwrap();
    let n: u32 = it.next().unwrap().parse().unwrap();
    let mut lc = LogComputer::default();
    if has != 0 {
        lc.set_logger();
    }
    let mut basic = MoreData::zeroed();
    basic.reset();
    let mut calc = DerivedInfo::zeroed();
    calc.reset();
    let mut ls = LoggerSettings::default();
    let mut ev: Vec<Event> = Vec::new();
    lc.reset();
    for _ in 0..n {
        let op: u32 = it.next().unwrap().parse().unwrap();
        let mut t: Vec<&str> = Vec::new();
        for _ in 0..4 {
            t.push(it.next().unwrap());
        }
        let bits: u32 = it.next().unwrap().parse().unwrap();
        let cs: u32 = it.next().unwrap().parse().unwrap();
        let cr: u32 = it.next().unwrap().parse().unwrap();
        basic.time = TimeStamp::new(g::h2d(t[0]));
        basic.clock = TimeStamp::new(g::h2d(t[1]));
        basic.location = g::geo(g::h2d(t[2]), g::h2d(t[3]));
        let ck = basic.clock;
        if bits & 1 != 0 {
            basic.location_available.update(ck);
        } else {
            basic.location_available.clear();
        }
        calc.circling_info.circling = (bits >> 1) & 1 != 0;
        ls.time_step_circling = cs;
        ls.time_step_cruise = cr;
        let mut ret: i64 = -1;
        match op {
            0 => ret = i64::from(lc.run(&basic, &calc, &ls, &mut ev)),
            1 => lc.reset(),
            2 => lc.start_task(&basic.info, &mut ev),
            _ => lc.set_fast_logging(),
        }
        o.push(';');
        g::i(o, ret);
        flush(o, &mut ev);
        g::loc(o, &lc.last_location);
        g::i(o, i64::from(lc.fast_log_num));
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
        if typ == "stats" {
            stats_case(&mut it, &mut o);
        } else if typ == "log" {
            log_case(&mut it, &mut o);
        }
        writeln!(out, "{}", o).unwrap();
    }
}
