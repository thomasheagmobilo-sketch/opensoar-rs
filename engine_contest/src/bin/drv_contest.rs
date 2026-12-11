// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber: gleiches Zeilenprotokoll wie vergleich/drv_contest.cpp.

use engine_contest::contest_manager::{ContestManager, ContestTraces};
use engine_contest::solvers::retrospective::Retrospective;
use engine_contest::contests::{contest_index_to_string, contest_to_string};
use engine_contest::solvers::contest_dijkstra::ContestDijkstra;
use engine_contest::solvers::triangle_contest::{TriangleContest, TriangleKind};
use engine_contest::{Contest, ContestResult, ContestSettings, ContestStatistics, ContestTracePoint, ContestTraceVector};
use engine_glide::SolverResult;
use engine_trace_wp::trace::{Trace, TracePoint};
use engine_trace_wp::waypoint::{Waypoint, Waypoints};
use geo_core::flat::FlatGeoPoint;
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

fn make_tp(it: &mut std::str::SplitWhitespace) -> TracePoint {
    let t: u32 = it.next().unwrap().parse().unwrap();
    let lo = hex_to_double(it.next().unwrap());
    let la = hex_to_double(it.next().unwrap());
    let al = hex_to_double(it.next().unwrap());
    let va = hex_to_double(it.next().unwrap());
    let dr: u32 = it.next().unwrap().parse().unwrap();
    TracePoint::new_f64(geo(lo, la), t, al, va, dr)
}

fn run_contest(it: &mut std::str::SplitWhitespace, sprint_window: u32) -> String {
    let mut o = String::new();
    let c: u32 = it.next().unwrap().parse().unwrap();
    let pt: u32 = it.next().unwrap().parse().unwrap();
    let hc: u32 = it.next().unwrap().parse().unwrap();
    let inc: u32 = it.next().unwrap().parse().unwrap();
    let mut full = Trace::new(120, u32::MAX, 1024);
    let mut tri = Trace::new(0, u32::MAX, 256);
    let mut sprint = Trace::new(0, sprint_window, 128);
    let mut m = ContestManager::new(Contest::from_index(c).unwrap(), pt != 0);
    m.set_incremental(inc != 0);
    m.set_handicap(hc);
    while let Some(op) = it.next() {
        match op {
            "P" => {
                let p = make_tp(it);
                let run = m.dreieck_laeuft();
                let (ms_f, ms_t) = (*full.get_modify_serial(), *tri.get_modify_serial());
                full.push_back(&p);
                tri.push_back(&p);
                sprint.push_back(&p);
                if run && (ms_f != *full.get_modify_serial() || ms_t != *tri.get_modify_serial()) {
                    // Original liest hier freigegebene Spurpunkte (Dreieckslöser läuft, Master dünnt aus): UB, Szenario endet
                    o.push_str(" UB");
                    break;
                }
            }
            "U" => {
                let t = ContestTraces { full: &full, triangle: &tri, sprint: &sprint };
                let r = m.update_idle(&t, false);
                dump_mgr(&mut o, &m, r);
            }
            "X" => {
                let t = ContestTraces { full: &full, triangle: &tri, sprint: &sprint };
                let r = m.solve_exhaustive(&t);
                dump_mgr(&mut o, &m, r);
            }
            "XL" => {
                let i: u32 = it.next().unwrap().parse().unwrap();
                let ts: u32 = it.next().unwrap().parse().unwrap();
                let t = ContestTraces { full: &full, triangle: &tri, sprint: &sprint };
                let r = m.solve_exhaustive_limits(&t, i, ts);
                dump_mgr(&mut o, &m, r);
            }
            "PD" => {
                let p = make_tp(it);
                let t = ContestTraces { full: &full, triangle: &tri, sprint: &sprint };
                m.set_predicted(&t, &p);
                dump_mgr(&mut o, &m, false);
            }
            "R" => {
                m.reset();
                dump_mgr(&mut o, &m, false);
            }
            "SC" => {
                let k: u32 = it.next().unwrap().parse().unwrap();
                m.set_contest(Contest::from_index(k).unwrap());
                o.push_str(" sc");
            }
            "SH" => {
                let k: u32 = it.next().unwrap().parse().unwrap();
                m.set_handicap(k);
                o.push_str(" sh");
            }
            "SI" => {
                let k: u32 = it.next().unwrap().parse().unwrap();
                m.set_incremental(k != 0);
                o.push_str(" si");
            }
            "G" => {
                fn cd(o: &mut String, n: &str, c: &ContestDijkstra) {
                    write!(o, " {}=", n).unwrap();
                    dump_sol(o, c.get_current_path());
                    if c.get_current_path().len() >= c.num_stages() as usize {
                        o.push('/');
                        dump_res(o, &c.calculate_result());
                    }
                    write!(o, "/{},{}", c.get_trace_manager().n_points, c.num_stages()).unwrap();
                }
                fn tri(o: &mut String, n: &str, c: &TriangleContest) {
                    write!(o, " {}=", n).unwrap();
                    if c.solution_size() == 5 {
                        dump_sol(o, c.get_current_path());
                    } else {
                        o.push('-');
                    }
                    if c.get_trace_manager().n_points >= 1 {
                        o.push('/');
                        dump_res(o, &c.calculate_result());
                    }
                    write!(o, "/{}", c.get_trace_manager().n_points).unwrap();
                }
                cd(&mut o, "c", &m.olc_classic);
                cd(&mut o, "s", &m.olc_sprint);
                cd(&mut o, "q", &m.dmst_quad);
                cd(&mut o, "x", &m.xcontest_free);
                tri(&mut o, "f", &m.olc_fai);
                tri(&mut o, "xt", &m.xcontest_triangle);
                tri(&mut o, "wf", &m.weglide_fai);
                tri(&mut o, "dt", &m.dhv_xc_triangle);
                o.push_str(" lg=");
                dump_sol_d(&mut o, m.olc_league.get_current_path(), true);
                o.push('/');
                dump_res(&mut o, &m.olc_league.calculate_result());
                o.push_str(" pl=");
                dump_sol(&mut o, m.olc_plus.get_current_path());
                o.push('/');
                dump_res(&mut o, &m.olc_plus.calculate_result());
                o.push_str(" wl=");
                dump_sol(&mut o, m.weglide_free.get_current_path());
                if !m.weglide_free.get_current_path().is_empty() {
                    o.push('/');
                    dump_res(&mut o, &m.weglide_free.calculate_result());
                }
            }
            "SV" => {
                let k: u32 = it.next().unwrap().parse().unwrap();
                let ex: u32 = it.next().unwrap().parse().unwrap();
                if (k == 5 || k == 6 || k == 7) && m.dreieck_laeuft() {
                    o.push_str(" sv-skip");
                } else {
                    let e = ex != 0;
                    let r = match k {
                        0 => m.olc_classic.solve(&full, e),
                        1 => m.olc_sprint.solve(&sprint, e),
                        2 => m.dmst_quad.solve(&full, e),
                        3 => m.xcontest_free.solve(&full, e),
                        4 => m.olc_plus.solve(e),
                        6 => m.charron_small.solve(&tri, e),
                        7 => m.charron_large.solve(&tri, e),
                        8 => m.olc_league.solve(&sprint, e),
                        9 => m.weglide_free.solve(e),
                        _ => m.olc_fai.solve(&tri, e),
                    };
                    write!(o, " sv={}", if r == SolverResult::VALID { 1 } else if r == SolverResult::FAILED { 2 } else { 3 }).unwrap();
                }
            }
            "UT" => {
                let fo: u32 = it.next().unwrap().parse().unwrap();
                m.olc_sprint.update_trace(&sprint, fo != 0);
                write!(o, " ut{}", m.olc_sprint.n_points()).unwrap();
            }
            "TD" => {
                let run = m.dreieck_laeuft();
                full.clear();
                tri.clear();
                sprint.clear();
                let a = m.olc_fai.solve(&tri, false);
                let b = m.xcontest_triangle.solve(&tri, false);
                let c2 = m.dhv_xc_triangle.solve(&tri, false);
                let d = m.weglide_fai.solve(&tri, false);
                write!(o, " td{}{}{}{}{}", if run { 1 } else { 0 }, a as i32, b as i32, c2 as i32, d as i32).unwrap();
            }
            "TS" => {
                let ex: u32 = it.next().unwrap().parse().unwrap();
                let e = ex != 0;
                o.push_str(" ts");
                macro_rules! ts {
                    ($s:expr) => {
                        if !$s.is_running() || $s.tm.n_points < 3 {
                            write!(o, "{}", $s.solve(&tri, e) as i32).unwrap();
                        } else {
                            o.push('x');
                        }
                    };
                }
                ts!(m.olc_fai);
                ts!(m.xcontest_triangle);
                ts!(m.dhv_xc_triangle);
                ts!(m.weglide_fai);
            }
            "TR" => {
                o.push_str(" tr");
                for c in [&m.olc_fai, &m.weglide_fai] {
                    if c.solution_size() == 5 {
                        o.push('/');
                        dump_res(&mut o, &c.calculate_result());
                    } else {
                        o.push_str("/-");
                    }
                }
            }
            "TC" => {
                let run = m.dreieck_laeuft();
                full.clear();
                tri.clear();
                sprint.clear();
                if run {
                    o.push_str(" UB");
                    break;
                }
                o.push_str(" tc");
            }
            _ => panic!("unbekannte Operation {}", op),
        }
    }
    o
}

#[allow(clippy::field_reassign_with_default)] // Ablauf wie C++
fn run_misc(it: &mut std::str::SplitWhitespace) -> String {
    let mut o = String::new();
    let mut st = ContestStatistics::new();
    for i in 0..4usize {
        st.result[i].score = hex_to_double(it.next().unwrap());
        st.result[i].distance = hex_to_double(it.next().unwrap());
        st.result[i].time = hex_to_double(it.next().unwrap());
        let n: u32 = it.next().unwrap().parse().unwrap();
        st.solution[i].clear();
        for _ in 0..n {
            let t: u32 = it.next().unwrap().parse().unwrap();
            let lo = hex_to_double(it.next().unwrap());
            let la = hex_to_double(it.next().unwrap());
            let mut p = ContestTracePoint::default();
            p.time = t;
            p.location = geo(lo, la);
            st.solution[i].push(p);
        }
    }
    for idx in -1..4i32 {
        write!(o, " i{}=", idx).unwrap();
        dump_res(&mut o, st.get_result(idx));
        o.push('/');
        dump_sol(&mut o, st.get_solution(idx));
    }
    for i in 0..4usize {
        write!(o, " r{}={},{}", i, st.result[i].is_defined() as u32, d2h(st.result[i].get_speed())).unwrap();
        if st.solution[i].len() >= 2 {
            let (x, y) = (&st.solution[i][0], &st.solution[i][1]);
            write!(
                o,
                ",{}{}{},{}",
                x.is_older_than(y) as u32,
                x.is_newer_than(y) as u32,
                x.is_defined() as u32,
                d2h(x.distance_to(&y.location))
            )
            .unwrap();
            if !x.is_newer_than(y) {
                write!(o, ",{}", y.delta_time(x)).unwrap();
            }
        }
    }
    let mut s = ContestSettings::default();
    s.set_defaults();
    let s2 = ContestSettings::new();
    assert_eq!(s, s2);
    write!(o, " set={}{}{},{}", s.enable as u32, s.predict as u32, s.contest as u32, s.handicap).unwrap();
    for i in 0..20u32 {
        let n = match Contest::from_index(i) {
            Some(c) => contest_to_string(c),
            None => contest_index_to_string(i),
        };
        write!(o, " {}:{}", n.unwrap_or("null"), Contest::from_index(i).is_some() as u32).unwrap();
    }
    o
}

fn run_retro(it: &mut std::str::SplitWhitespace) -> String {
    let mut o = String::new();
    let nw: u32 = it.next().unwrap().parse().unwrap();
    let mut wps = Waypoints::new();
    let mut wl: Vec<GeoPoint> = Vec::new();
    for _ in 0..nw {
        let lo = hex_to_double(it.next().unwrap());
        let la = hex_to_double(it.next().unwrap());
        wl.push(geo(lo, la));
        let mut w = Waypoint::new(geo(lo, la));
        w.id = 0;
        w.flat_location = FlatGeoPoint::new(0, 0);
        wps.append_new(w);
    }
    wps.optimise();
    let mut r = Retrospective::new();
    let sr_tok = it.next().unwrap();
    // mut2: "D" = Suchradius exakt gleich dem Abstand der Wegpunkte 1 und 2 (Grenzfall dist_wpwp == search_range)
    r.search_range = if sr_tok == "D" { wl[1].distance(&wl[2]) } else { hex_to_double(sr_tok) };
    r.angle_tolerance = Angle::degrees(hex_to_double(it.next().unwrap()));
    let ns: u32 = it.next().unwrap().parse().unwrap();
    for _ in 0..ns {
        let lo = it.next().unwrap();
        let la = it.next().unwrap();
        if lo == "CLR" {
            r.reset();
            o.push_str(" c");
            continue;
        }
        let ch = r.update_sample(&wps, &geo(hex_to_double(lo), hex_to_double(la)));
        write!(o, " {}", if ch { 1 } else { 0 }).unwrap();
    }
    let l = r.get_near_waypoint_list();
    let (mut da, mut dc) = (0.0, 0.0);
    r.calc_distances(&mut da, &mut dc);
    write!(o, " |{}|{},{}", l.len(), d2h(da), d2h(dc)).unwrap();
    let mut first = true;
    for n in &l {
        write!(
            o,
            ";{},{},{},{},{},{},{}",
            n.waypoint.0.borrow().id,
            d2h(n.location.longitude.native_value()),
            d2h(n.location.latitude.native_value()),
            d2h(n.range),
            d2h(n.leg_in),
            d2h(n.actual_in),
            if first { "-".to_string() } else { d2h(n.bearing.native_value()) }
        )
        .unwrap();
        first = false;
    }
    o
}

// Modus "B" (w21): eigenstaendiger TriangleContest (TriangleKind::Base), wie run_basetri im C++-Treiber.
fn run_basetri(it: &mut std::str::SplitWhitespace) -> String {
    let mut o = String::new();
    let pt: u32 = it.next().unwrap().parse().unwrap();
    let hc: u32 = it.next().unwrap().parse().unwrap();
    let inc: u32 = it.next().unwrap().parse().unwrap();
    let mut tri = Trace::new(0, u32::MAX, 256);
    let mut t = TriangleContest::new(TriangleKind::Base, pt != 0);
    t.reset();
    t.set_incremental(inc != 0);
    t.set_handicap(hc);
    fn dump(o: &mut String, t: &TriangleContest) {
        write!(o, " n={} cur=", t.get_trace_manager().n_points).unwrap();
        if t.solution_size() == 5 {
            dump_sol(o, t.get_current_path());
        } else {
            o.push('-');
        }
        if t.get_trace_manager().n_points >= 1 {
            o.push('/');
            dump_res(o, &t.calculate_result());
        }
        o.push_str(" best=");
        dump_res(o, t.get_best_result());
        o.push('/');
        dump_sol(o, t.get_best_solution());
    }
    while let Some(op) = it.next() {
        match op {
            "P" => {
                let p = make_tp(it);
                tri.push_back(&p);
            }
            "S" => {
                let ex: u32 = it.next().unwrap().parse().unwrap();
                let r = t.solve(&tri, ex != 0);
                write!(o, " s{}", r as i32).unwrap();
                dump(&mut o, &t);
            }
            "PD" => {
                let p = make_tp(it);
                let r = t.set_predicted(&tri, &p);
                write!(o, " pd{}", if r { 1 } else { 0 }).unwrap();
                dump(&mut o, &t);
            }
            "R" => {
                t.reset();
                o.push_str(" r");
                dump(&mut o, &t);
            }
            "SI" => {
                let k: u32 = it.next().unwrap().parse().unwrap();
                t.set_incremental(k != 0);
                o.push_str(" si");
            }
            _ => std::process::exit(2),
        }
    }
    o
}

fn main() {
    let stdin = io::stdin();
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let mut it = line.split_whitespace();
        let mode = it.next().unwrap_or("");
        let res = if mode == "Z" {
            run_contest(&mut it, 7200)
        } else if mode == "ZW" {
            // cova9: wie Z, aber mit eigenem Zeitfenster der Sprint-Spur
            let w: u32 = it.next().unwrap().parse().unwrap();
            run_contest(&mut it, w)
        } else if mode == "T" {
            run_retro(&mut it)
        } else if mode == "M" {
            run_misc(&mut it)
        } else if mode == "L" {
            // mut2: OLCTriangleValidator::is_integral direkt (schnelle Vorpruefungen umgangen)
            let mut g = Vec::new();
            for _ in 0..3 {
                let lo = hex_to_double(it.next().unwrap());
                let la = hex_to_double(it.next().unwrap());
                g.push(geo(lo, la));
            }
            let v = engine_contest::solvers::olc_triangle_rules::OLCTriangleValidator::new(0);
            let r = v.is_integral(&g[0], &g[1], &g[2], 0, 0, |_: &GeoPoint, _: &GeoPoint| 1u32, |p: &GeoPoint| *p);
            String::from(if r { " L1" } else { " L0" })
        } else if mode == "B" {
            run_basetri(&mut it)
        } else if mode == "L2" {
            // w18: is_integral mit frei waehlbaren Schwellen
            let large: u32 = it.next().unwrap().parse().unwrap();
            let sh: u32 = it.next().unwrap().parse().unwrap();
            let lg: u32 = it.next().unwrap().parse().unwrap();
            let md: u32 = it.next().unwrap().parse().unwrap();
            let mut g = Vec::new();
            for _ in 0..3 {
                let lo = hex_to_double(it.next().unwrap());
                let la = hex_to_double(it.next().unwrap());
                g.push(geo(lo, la));
            }
            let v = engine_contest::solvers::olc_triangle_rules::OLCTriangleValidator::new(large);
            let r = v.is_integral(&g[0], &g[1], &g[2], sh, lg, |_: &GeoPoint, _: &GeoPoint| md, |p: &GeoPoint| *p);
            String::from(if r { " L1" } else { " L0" })
        } else if mode == "E" {
            // mut2: Iterationsreihenfolge der kopierten Kantentabelle (libc++-Nachbildung)
            let n: usize = it.next().unwrap().parse().unwrap();
            let mut ins = Vec::with_capacity(n);
            for _ in 0..n {
                let st: u32 = it.next().unwrap().parse().unwrap();
                let pt: u32 = it.next().unwrap().parse().unwrap();
                ins.push(engine_glide::path_solvers::scan_task_point::ScanTaskPoint::new(st, pt));
            }
            let src = engine_contest::solvers::contest_dijkstra::libcxx_iteration_order(&ins);
            let copy = engine_contest::solvers::contest_dijkstra::libcxx_iteration_order(&src);
            let mut o = String::new();
            for k in copy {
                write!(o, "{},{} ", k.get_stage_number(), k.get_point_index()).unwrap();
            }
            o
        } else {
            String::new()
        };
        println!("{}", res);
    }
}
