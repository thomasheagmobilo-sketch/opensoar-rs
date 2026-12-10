// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber k12_trace / k12_contest: Spiegel von vergleich/drv_k12_trace.cpp (Format siehe dort).
#[path = "k1_gemein/mod.rs"]
mod g;

use basis_core::TimeStamp;
use computer::contest_computer::ContestComputer;
use computer::state::{DerivedInfo, MoreData};
use computer::trace_computer::TraceComputer;
use engine_contest::{Contest, ContestManager, ContestResult, ContestSettings, ContestStatistics, ContestTraceVector};
use engine_trace_wp::trace::{Trace, TracePoint, TracePointVector};
use geo_core::GeoPoint;

use math_core::Angle;
use std::fmt::Write as _;
use std::io::{self, BufRead};

fn hex_to_double(s: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(s, 16).unwrap())
}

fn d2h(d: f64) -> String {
    format!("{:016x}", d.to_bits())
}

fn geo(lon: f64, lat: f64) -> GeoPoint {
    GeoPoint::new(Angle::degrees(lon), Angle::degrees(lat))
}

fn dump_res(o: &mut String, r: &ContestResult) {
    write!(o, "{},{},{}", d2h(r.score), d2h(r.distance), d2h(r.time)).unwrap();
}

fn dump_sol(o: &mut String, v: &ContestTraceVector) {
    dump_sol_d(o, v, false)
}

fn dump_sol_d(o: &mut String, v: &ContestTraceVector, defonly: bool) {
    write!(o, "{}:", v.len()).unwrap();
    for (i, p) in v.iter().enumerate() {
        if defonly && !p.is_defined() {
            // gelöschter Punkt: Ort ist im Original nicht belegt
            write!(o, "{}{},-", if i > 0 { ";" } else { "" }, p.get_time()).unwrap();
            continue;
        }
        write!(
            o,
            "{}{},{},{}",
            if i > 0 { ";" } else { "" },
            p.get_time(),
            d2h(p.get_location().longitude.native_value()),
            d2h(p.get_location().latitude.native_value())
        )
        .unwrap();
    }
}

fn dump_best(o: &mut String, n: &str, r: &ContestResult, s: &ContestTraceVector) {
    if r.score == 0.0 && r.distance == 0.0 && s.is_empty() {
        return;
    }
    write!(o, " {}=", n).unwrap();
    dump_res(o, r);
    o.push('/');
    dump_sol(o, s);
}

fn dump_mgr(o: &mut String, m: &ContestManager, r: bool) {
    write!(o, " {}", if r { 1 } else { 0 }).unwrap();
    let st = m.get_stats();
    for i in 0..4usize {
        write!(o, " s{}=", i).unwrap();
        dump_res(o, &st.result[i]);
        o.push('/');
        dump_sol(o, &st.solution[i]);
    }
    macro_rules! best {
        ($x:ident) => {
            dump_best(o, stringify!($x), m.$x.get_best_result(), m.$x.get_best_solution())
        };
    }
    best!(olc_sprint);
    best!(olc_fai);
    best!(olc_classic);
    best!(olc_league);
    best!(olc_plus);
    best!(dmst_quad);
    best!(xcontest_free);
    best!(xcontest_triangle);
    best!(dhv_xc_free);
    best!(dhv_xc_triangle);
    best!(sis_at);
    best!(net_coupe);
    best!(weglide_free);
    best!(weglide_distance);
    best!(weglide_fai);
    best!(weglide_or);
    best!(charron_small);
    best!(charron_large);
}

fn mixu(h: u64, v: u64) -> u64 {
    (h ^ v).wrapping_mul(1099511628211).wrapping_add(0x9e3779b97f4a7c15)
}
fn mixd(h: u64, d: f64) -> u64 {
    mixu(h, d.to_bits())
}
fn hash_pts(v: &TracePointVector) -> u64 {
    let mut h: u64 = 1469598103934665603;
    for p in v.0.iter() {
        h = mixu(h, p.time as u64);
        h = mixd(h, p.get_location().longitude.native_value());
        h = mixd(h, p.get_location().latitude.native_value());
        h = mixd(h, p.get_altitude());
        h = mixd(h, p.get_vario());
        h = mixu(h, p.engine_noise_level as u64);
        h = mixu(h, p.drift_factor as u64);
    }
    h
}
fn hash_trace(t: &Trace) -> u64 {
    let mut v = TracePointVector::default();
    t.get_points(&mut v);
    if std::env::var("K12P").is_ok() {
        for p in v.0.iter() {
            eprintln!("{} {:016x} {:016x} {:016x} {:016x} {} {}", p.time, mixd(0, p.get_location().longitude.native_value()), mixd(0, p.get_location().latitude.native_value()), mixd(0, p.get_altitude()), mixd(0, p.get_vario()), p.engine_noise_level, p.drift_factor);
        }
    }
    mixu(hash_pts(&v), v.0.len() as u64)
}
fn dump_cstats(o: &mut String, st: &ContestStatistics) {
    for i in 0..4usize {
        write!(o, " s{}=", i).unwrap();
        dump_res(o, &st.result[i]);
        o.push('/');
        dump_sol(o, &st.solution[i]);
    }
}
fn make_tp(it: &mut std::str::SplitWhitespace) -> TracePoint {
    let t: u32 = it.next().unwrap().parse().unwrap();
    let lo = hex_to_double(it.next().unwrap());
    let la = hex_to_double(it.next().unwrap());
    let al = hex_to_double(it.next().unwrap());
    let va = hex_to_double(it.next().unwrap());
    let dr: u32 = it.next().unwrap().parse().unwrap();
    TracePoint::new_f64(geo(lo, la), t, al, va, dr)
}

fn main() {
    let stdin = io::stdin();
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let mut it = line.split_whitespace();
        let _typ = it.next().unwrap();
        let en: u32 = it.next().unwrap().parse().unwrap();
        let hc: u32 = it.next().unwrap().parse().unwrap();
        let ct: u32 = it.next().unwrap().parse().unwrap();
        let n: u32 = it.next().unwrap().parse().unwrap();
        let mut tc = TraceComputer::new();
        let mut cc = ContestComputer::new();
        let mut settings = ContestSettings::new();
        settings.enable = en != 0;
        settings.handicap = hc;
        settings.contest = Contest::from_index(ct).unwrap();
        let mut stats = ContestStatistics::default();
        stats.reset();
        let mut o = String::new();
        let mut basic = MoreData::zeroed();
        let mut calc = DerivedInfo::zeroed();
        for k in 0..n {
            let t = g::h2d(it.next().unwrap());
            let la = g::h2d(it.next().unwrap());
            let lo = g::h2d(it.next().unwrap());
            let al = g::h2d(it.next().unwrap());
            let ne = g::h2d(it.next().unwrap());
            let noise: u32 = it.next().unwrap().parse().unwrap();
            let flags: u32 = it.next().unwrap().parse().unwrap();
            let op = it.next().unwrap();
            basic.clock = TimeStamp::new(k as f64);
            let clock = basic.clock;
            let v = |v: &mut nmea::validity::Validity, bit: u32| {
                if (flags >> bit) & 1 != 0 {
                    v.update(clock);
                } else {
                    v.clear();
                }
            };
            basic.time = TimeStamp::new(t);
            v(&mut basic.time_available, 0);
            basic.location = g::geo(la, lo);
            v(&mut basic.location_available, 1);
            v(&mut basic.gps_altitude_available, 2);
            v(&mut basic.baro_altitude_available, 3);
            basic.nav_altitude = al;
            basic.netto_vario = ne;
            basic.engine_noise_level = noise;
            v(&mut basic.engine_noise_level_available, 5);
            calc.flight.flying = (flags >> 4) & 1 != 0;
            let run = cc.manager().dreieck_laeuft();
            let (ms_f, ms_t) = (*tc.full.get_modify_serial(), *tc.contest.get_modify_serial());
            tc.update(&settings, &basic, &calc);
            if run && (ms_f != *tc.full.get_modify_serial() || ms_t != *tc.contest.get_modify_serial()) {
                o.push_str(" UB");
                break;
            }
            write!(o, " n{},{},{}", tc.full.size(), tc.contest.size(), tc.sprint.size()).unwrap();
            match op {
                "S" => {
                    cc.solve(&tc, &settings, &mut stats);
                    dump_cstats(&mut o, &stats);
                }
                "E" => {
                    let r = cc.solve_exhaustive(&tc, &settings, &mut stats);
                    write!(o, " x{}", r as u32).unwrap();
                    dump_cstats(&mut o, &stats);
                }
                "PD" => {
                    let p = make_tp(&mut it);
                    cc.set_predicted(&tc, &p);
                }
                "R" => {
                    tc.reset();
                    cc.reset();
                    o.push_str(" r");
                }
                "CS" => {
                    let e2: u32 = it.next().unwrap().parse().unwrap();
                    let h2: u32 = it.next().unwrap().parse().unwrap();
                    let c2: u32 = it.next().unwrap().parse().unwrap();
                    settings.enable = e2 != 0;
                    settings.handicap = h2;
                    settings.contest = Contest::from_index(c2).unwrap();
                }
                "LC" => {
                    let mt: u32 = it.next().unwrap().parse().unwrap();
                    let la2 = g::h2d(it.next().unwrap());
                    let lo2 = g::h2d(it.next().unwrap());
                    let rs = g::h2d(it.next().unwrap());
                    let mut v = TracePointVector::default();
                    tc.locked_copy_to_resolution(&mut v, mt, &g::geo(la2, lo2), rs);
                    write!(o, " c{},{}", v.0.len(), hash_pts(&v)).unwrap();
                }
                "LA" => {
                    let mut v = TracePointVector::default();
                    tc.locked_copy_to(&mut v);
                    write!(o, " c{},{}", v.0.len(), hash_pts(&v)).unwrap();
                }
                _ => {}
            }
            if k % 16 == 15 || k + 1 == n {
                write!(o, " H{},{},{}", hash_trace(&tc.full), hash_trace(&tc.contest), hash_trace(&tc.sprint)).unwrap();
            }
        }
        dump_mgr(&mut o, cc.manager(), false);
        println!("{}", o);
    }
}
