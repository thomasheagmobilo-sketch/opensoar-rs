// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use basis_core::TimeStamp;
use engine_glide::glide_solvers::glue_glide_state::TaskPointLike;
use engine_glide::navigation::trace_history::{MoreData, TraceHistory, TraceVariableHistory, Validity};
use engine_glide::path_solvers::nav_dijkstra::NavDijkstraHooks;
use engine_glide::task_solution::{
    glide_solution_planned, glide_solution_travelled, OrderedTaskPointLike,
    glide_solution_remaining_geo, glide_solution_remaining_point, glide_solution_sink,
};
use engine_glide::{
    angle_to_gradient, gradient_valid, AircraftState, AircraftStateFilter, Dijkstra, FloatDuration,
    GlidePolar, GlideResult, GlideSettings, GlideState, MacCready, NavDijkstra, PolarCoefficients,
    ScanTaskPoint, SolverResult, ThermalBand, ThermalEncounterBand, ThermalEncounterCollection,
    ThermalSlice,
};
use geo_core::{GeoPoint, GeoVector, SpeedVector};
use math_core::Angle;
use std::io::{self, BufRead};

fn double_to_hex(x: f64) -> String {
    format!("{:016x}", x.to_bits())
}

fn hex_to_double(s: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(s, 16).unwrap())
}

struct Args<'a> {
    it: std::str::SplitWhitespace<'a>,
}

impl<'a> Args<'a> {
    fn new(line: &'a str) -> Self {
        Self {
            it: line.split_whitespace(),
        }
    }

    fn n(&mut self) -> f64 {
        hex_to_double(self.it.next().unwrap())
    }

    fn a(&mut self) -> Angle {
        Angle::native(self.n())
    }

    fn i(&mut self) -> i32 {
        self.it.next().unwrap().parse().unwrap()
    }

    fn u(&mut self) -> u32 {
        self.it.next().unwrap().parse().unwrap()
    }

    fn f(&mut self) -> f64 {
        self.it.next().unwrap().parse().unwrap()
    }

    fn wind(&mut self) -> SpeedVector {
        SpeedVector::from_xy(self.n(), self.n())
    }
}

fn d(out: &mut Vec<String>, x: f64) {
    out.push(double_to_hex(x));
}

fn u(out: &mut Vec<String>, x: u32) {
    out.push(x.to_string());
}

fn b(out: &mut Vec<String>, x: bool) {
    out.push((x as u8).to_string());
}

fn canonical(r: &mut GlideResult) {
    if !r.is_defined() {
        r.head_wind = 0.0;
        r.v_opt = 0.0;
        r.min_arrival_altitude = 0.0;
        r.vector = GeoVector::invalid();
        r.pure_glide_min_arrival_altitude = 0.0;
        r.pure_glide_height = 0.0;
        r.pure_glide_altitude_difference = 0.0;
        r.cruise_track_bearing = Angle::zero();
        r.effective_wind_angle = Angle::zero();
        r.height_climb = 0.0;
        r.height_glide = 0.0;
        r.time_elapsed = 0.0;
        r.time_virtual = 0.0;
        r.altitude_difference = 0.0;
        r.effective_wind_speed = 0.0;
    } else {
        r.cruise_track_bearing = Angle::zero();
        r.time_virtual = 0.0;
        if !r.is_ok() {
            r.pure_glide_height = 0.0;
            r.height_climb = 0.0;
            r.height_glide = 0.0;
            r.time_elapsed = 0.0;
            r.pure_glide_altitude_difference = 0.0;
            r.head_wind = 0.0;
            r.v_opt = 0.0;
        }
    }
}

fn rs(out: &mut Vec<String>, r: &GlideResult) {
    u(out, r.validity as u32);
    d(out, r.vector.distance);
    d(out, r.vector.bearing.native_value());
    d(out, r.head_wind);
    d(out, r.v_opt);
    d(out, r.altitude_difference);
    d(out, r.pure_glide_height);
    d(out, r.height_climb);
    d(out, r.height_glide);
    d(out, r.time_elapsed);
    d(out, r.time_virtual);
    b(out, r.is_final_glide());
}

fn out_rs(out: &mut Vec<String>, mut r: GlideResult) {
    canonical(&mut r);
    rs(out, &r);
}

fn make_settings(drift: bool) -> GlideSettings {
    let mut s = GlideSettings::new();
    s.set_defaults();
    s.predict_wind_drift = drift;
    s
}

fn make_polar(mc: f64, bugs: f64, ballast: f64) -> GlidePolar {
    GlidePolar::new(mc, bugs, ballast)
}

fn make_state(time: f64, lat: f64, lon: f64, alt: f64, gs: f64, track: f64, vario: f64) -> AircraftState {
    let mut s = AircraftState::blank();
    s.time = TimeStamp::new(time);
    s.location = GeoPoint::new(Angle::native(lon), Angle::native(lat));
    s.altitude = alt;
    s.ground_speed = gs;
    s.true_airspeed = gs;
    s.track = Angle::native(track);
    s.vario = vario;
    s.netto_vario = vario;
    s
}

struct FakeTaskPoint {
    vec: GeoVector,
    elev: f64,
}

impl TaskPointLike for FakeTaskPoint {
    fn vector_remaining(&self, _location: GeoPoint) -> GeoVector {
        self.vec
    }

    fn elevation(&self) -> f64 {
        self.elev
    }
}

struct FakeOrdered {
    planned: GeoVector,
    travelled: GeoVector,
    elev: f64,
}

impl TaskPointLike for FakeOrdered {
    fn vector_remaining(&self, _location: GeoPoint) -> GeoVector {
        self.planned
    }

    fn elevation(&self) -> f64 {
        self.elev
    }
}

impl OrderedTaskPointLike for FakeOrdered {
    fn vector_planned(&self) -> GeoVector {
        self.planned
    }

    fn vector_travelled(&self) -> GeoVector {
        self.travelled
    }
}

struct TestNavHooks {
    stages: u32,
    mode: u32,
}

impl NavDijkstraHooks for TestNavHooks {
    fn add_edges(&mut self, node: ScanTaskPoint, dijkstra: &mut Dijkstra<ScanTaskPoint, u32>) {
        let stage = node.get_stage_number();
        let point = node.get_point_index();
        if self.mode != 1 && stage + 1 < self.stages {
            for j in 0..2 {
                dijkstra.link(
                    ScanTaskPoint::new(stage + 1, j),
                    node,
                    10 + stage * 10 + point * 2 + j,
                );
            }
        }
    }
}

fn read_slice(a: &mut Args<'_>) -> ThermalSlice {
    ThermalSlice {
        w_t: a.n(),
        w_n: a.n(),
        n: a.n(),
        time: a.n(),
        dt: a.n(),
    }
}

fn out_slice(out: &mut Vec<String>, s: &ThermalSlice) {
    d(out, s.w_t);
    d(out, s.w_n);
    d(out, s.n);
    d(out, s.time);
    d(out, s.dt);
}

#[allow(unused_assignments)] // Zuweisungsfolge wie C++ (Treiber/Port 1:1)
#[allow(unused_variables)] // Zuweisungsfolge wie C++ (Treiber/Port 1:1)
fn main() {
    let stdin = io::stdin();
    let mut last_other = (0.0, 0.0);

    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let mut a = Args::new(&line);
        let cmd = match a.it.next() {
            Some(c) => c,
            None => continue,
        };
        let mut o: Vec<String> = Vec::new();

        match cmd {
            "glidesettings" => {
                let mut s = GlideSettings::new();
                s.set_defaults();
                b(&mut o, s.predict_wind_drift);
            }

            "polarcoeff" => {
                let v1 = a.n();
                let w1 = a.n();
                let v2 = a.n();
                let w2 = a.n();
                let v3 = a.n();
                let w3 = a.n();
                let v4 = a.n();
                let w4 = a.n();
                let v5 = a.n();
                let w5 = a.n();
                let p1 = PolarCoefficients::from_3vw(v1, v2, v3, w1, w2, w3);
                d(&mut o, p1.a);
                d(&mut o, p1.b);
                d(&mut o, p1.c);
                b(&mut o, p1.is_valid());
                let p2 = PolarCoefficients::from_2vw(v4, v5, w4, w5);
                d(&mut o, p2.a);
                d(&mut o, p2.b);
                d(&mut o, p2.c);
                let p3 = PolarCoefficients::invalid();
                d(&mut o, p3.a);
                d(&mut o, p3.b);
                d(&mut o, p3.c);
            }

            "glidepolar" => {
                let mc = a.n();
                let bugs = a.n();
                let ballast = a.n();
                let vmax = a.n();
                let ce = a.n();
                let newmc = a.n();
                let v = a.n();
                let n = a.n();
                let hw = a.n();
                let hf = a.n();
                let riskg = a.n();
                let cwind = a.n();
                let nwind = a.n();
                let stfsink = a.n();
                let mut p = make_polar(mc, bugs, ballast);
                p.set_v_max(vmax, true);
                p.set_cruise_efficiency(ce);
                p.set_mc(newmc);
                d(&mut o, p.get_s_min());
                d(&mut o, p.get_v_min());
                d(&mut o, p.get_v_max());
                d(&mut o, p.get_s_max());
                d(&mut o, p.get_v_best_ld());
                d(&mut o, p.get_s_best_ld());
                d(&mut o, p.get_best_ld());
                d(&mut o, p.get_best_glide_ratio_speed(hw));
                d(&mut o, p.get_v_takeoff());
                d(&mut o, p.get_cruise_efficiency());
                d(&mut o, p.get_bugs());
                d(&mut o, p.get_ballast());
                b(&mut o, p.has_ballast());
                d(&mut o, p.get_ballast_litres());
                b(&mut o, p.is_ballastable());
                d(&mut o, p.get_mc());
                d(&mut o, p.get_inv_mc());
                d(&mut o, p.get_total_mass());
                d(&mut o, p.get_wing_loading());
                d(&mut o, p.sink_rate(v));
                d(&mut o, p.sink_rate_n(v, n));
                d(&mut o, p.m_sink_rate(v));
                d(&mut o, p.get_risk_mc(hf, riskg));
                d(&mut o, p.get_next_leg_eq_thermal(cwind, nwind));
                d(&mut o, p.speed_to_fly(stfsink, hw));
                d(&mut o, p.get_average_speed());
            }

            "glidepolarmass" => {
                let mc = a.n();
                let wing = a.n();
                let refm = a.n();
                let emptym = a.n();
                let crewm = a.n();
                let ratio = a.n();
                let litres = a.n();
                let v1 = a.n();
                let w1 = a.n();
                let v2 = a.n();
                let w2 = a.n();
                let v3 = a.n();
                let w3 = a.n();
                let mut p = make_polar(mc, 1.0, 0.0);
                p.set_wing_area(wing);
                p.set_reference_mass(refm, true);
                p.set_empty_mass(emptym, true);
                p.set_crew_mass(crewm, true);
                p.set_ballast_ratio(ratio);
                p.set_ballast_litres(litres);
                p.set_coefficients(PolarCoefficients::from_3vw(v1, v2, v3, w1, w2, w3), true);
                d(&mut o, p.get_total_mass());
                d(&mut o, p.get_wing_loading());
                d(&mut o, p.get_ballast_ratio());
                d(&mut o, p.get_ballast());
                d(&mut o, p.get_ballast_litres());
                d(&mut o, p.sink_rate(20.0));
                d(&mut o, p.get_coefficients().a);
                d(&mut o, p.get_coefficients().b);
                d(&mut o, p.get_coefficients().c);
                d(&mut o, p.get_real_coefficients().a);
                d(&mut o, p.get_real_coefficients().b);
                d(&mut o, p.get_real_coefficients().c);
            }

            "glidepolarinvalid" => {
                let mc = a.n();
                let inv = GlidePolar::invalid();
                b(&mut o, inv.is_valid());
                d(&mut o, 0.0);
                d(&mut o, 0.0);
                let mut p = make_polar(mc, 1.0, 0.0);
                p.set_invalid();
                b(&mut o, p.is_valid());
                d(&mut o, 0.0);
            }

            "glidepolarmisc" => {
                let mc = a.n();
                let bugs = a.n();
                let ballast = a.n();
                let dist = a.n();
                let bearing = a.a();
                let htarget = a.n();
                let alt = a.n();
                let wind = a.wind();
                let track = a.a();
                let sink = a.n();
                let headwind = a.n();
                let stfsink = a.n();
                let alt2 = a.n();
                let wind2 = a.wind();
                let p = make_polar(mc, bugs, ballast);
                let task = GlideState::new(GeoVector::new(dist, bearing), htarget, alt, wind);
                let task2 = GlideState::new(GeoVector::new(dist, bearing), htarget, alt2, wind2);
                let mut state = AircraftState::blank();
                state.altitude = alt2;
                state.wind = wind2;
                state.track = track;
                b(&mut o, p.is_glide_possible(&task));
                d(&mut o, p.speed_to_fly(stfsink, headwind));
                d(&mut o, p.get_ld_over_ground_track(track, wind));
                d(&mut o, p.get_ld_over_ground_state(&state));
                b(&mut o, p.is_glide_possible(&task2));
                let _ = sink;
            }

            "glidestate" => {
                let dist = a.n();
                let bearing = a.a();
                let htarget = a.n();
                let altitude = a.n();
                let wind = a.wind();
                let veff = a.n();
                let climbtime: FloatDuration = a.n();
                let nwind = a.wind();
                let mut gs = GlideState::new(
                    GeoVector::new(dist, bearing),
                    htarget,
                    altitude,
                    wind,
                );
                d(&mut o, gs.vector.distance);
                d(&mut o, gs.vector.bearing.native_value());
                d(&mut o, gs.min_arrival_altitude);
                d(&mut o, gs.altitude_difference);
                d(&mut o, gs.head_wind);
                d(&mut o, gs.effective_wind_angle.native_value());
                d(&mut o, gs.calc_average_speed(veff));
                d(&mut o, gs.drifted_distance(climbtime));
                gs.calc_speedups(nwind);
                d(&mut o, gs.head_wind);
                d(&mut o, gs.effective_wind_angle.native_value());
                d(&mut o, gs.calc_average_speed(veff));
                d(&mut o, gs.drifted_distance(climbtime));
            }

            "glideresult" => {
                let mc = a.n();
                let dist = a.n();
                let bearing = a.a();
                let htarget = a.n();
                let alt = a.n();
                let wind = a.wind();
                let v = a.n();
                let flag = a.i() != 0;
                let v2 = a.n();
                let dist2 = a.n();
                let bearing2 = a.a();
                let htarget2 = a.n();
                let alt2 = a.n();
                let wind2 = a.wind();
                let s = make_settings(flag);
                let p = make_polar(mc, 1.0, 0.0);
                let mac = MacCready::new_with_settings(&s, &p);
                let task1 = GlideState::new(GeoVector::new(dist, bearing), htarget, alt, wind);
                let task2 = GlideState::new(GeoVector::new(dist2, bearing2), htarget2, alt2, wind2);
                let mut r1 = mac.solve_glide(&task1, v, false);
                let mut r2 = mac.solve_glide(&task2, v2, false);
                canonical(&mut r1);
                canonical(&mut r2);
                r1.add(&r2);
                canonical(&mut r1);
                rs(&mut o, &r1);
                rs(&mut o, &r2);
                r2.reset();
                b(&mut o, r2.is_defined());
                d(&mut o, r2.vector.distance);
            }

            "instant" => {
                let mc = a.n();
                let legdist = a.n();
                let legbearing = a.a();
                let shw = a.n();
                let saltdiff = a.n();
                let track = a.a();
                let gs = a.n();
                let vario = a.n();
                let v = a.n();
                let wind = a.wind();
                let p = make_polar(v, 1.0, 0.0);
                let mut self_result = GlideResult::blank();
                self_result.head_wind = shw;
                self_result.altitude_difference = saltdiff;
                let mut leg = GlideResult::blank();
                leg.vector = GeoVector::new(legdist, legbearing);
                let mut ac = AircraftState::blank();
                ac.track = track;
                ac.ground_speed = gs;
                ac.vario = vario;
                ac.wind = wind;
                d(&mut o, self_result.instant_speed(&ac, &leg, &p));
                let _ = mc;
            }

            "maccready" => {
                let mc = a.n();
                let bugs = a.n();
                let ballast = a.n();
                let dist = a.n();
                let bearing = a.a();
                let htarget = a.n();
                let alt = a.n();
                let wind = a.wind();
                let v = a.n();
                let sink = a.n();
                let flag = a.i() != 0;
                let s = make_settings(flag);
                let p = make_polar(mc, bugs, ballast);
                let task = GlideState::new(GeoVector::new(dist, bearing), htarget, alt, wind);
                let mac = MacCready::new_with_settings(&s, &p);
                out_rs(&mut o, mac.solve(&task));
                out_rs(&mut o, mac.solve_sink(&task, sink));
                out_rs(&mut o, mac.solve_straight(&task));
                out_rs(&mut o, mac.solve_glide(&task, v, false));
                out_rs(&mut o, MacCready::solve_static(&s, &p, &task));
                out_rs(&mut o, MacCready::solve_sink_static(&s, &p, &task, sink));
                if p.get_mc() <= 0.0 {
                    out_rs(&mut o, mac.optimise_glide(&task, false));
                } else {
                    let mut skipped = GlideResult::blank();
                    skipped.reset();
                    canonical(&mut skipped);
                    out_rs(&mut o, skipped);
                }
            }

            "glidex" => {
                let mc = a.n();
                let bugs = a.n();
                let ballast = a.n();
                let dist = a.n();
                let bearing = a.a();
                let htarget = a.n();
                let alt = a.n();
                let wind = a.wind();
                let gload = a.n();
                let netto = a.n();
                let v = a.n();
                let rh = a.n();
                let rg = a.n();
                let bwb = a.n();
                let bwn = a.n();
                let bw = SpeedVector::from_xy(bwb, bwn);
                let bugs2 = a.n();
                let ballast2 = a.n();
                let track = a.a();
                let litres = a.n();
                let drift = a.i() != 0;
                let block = a.i() != 0;
                let inv = a.i() != 0;
                let s = make_settings(drift);
                let mut p = make_polar(mc, bugs, ballast);
                if inv {
                    p.set_invalid();
                }
                let task = GlideState::new(GeoVector::new(dist, bearing), htarget, alt, wind);
                let mac = MacCready::new_with_settings(&s, &p);
                let r = mac.solve(&task);
                out_rs(&mut o, r.clone());
                out_rs(&mut o, mac.solve_straight(&task));
                d(&mut o, task.wind_speed_squared());
                if !inv {
                    let r2 = mac.solve_glide(&task, v, false);
                    let mut rc = r2.clone();
                    rc.calc_deferred();
                    d(&mut o, if rc.is_ok() { rc.cruise_track_bearing.native_value() } else { 0.0 });
                    b(&mut o, r2.is_achievable());
                    if r2.is_ok() {
                    d(&mut o, r2.get_start_altitude());
                    d(&mut o, r2.get_arrival_altitude_self());
                    d(&mut o, r2.get_arrival_altitude(alt));
                    d(&mut o, r2.get_arrival_altitude_with_drift(alt));
                    d(&mut o, r2.get_pure_glide_altitude_difference(alt));
                    d(&mut o, r2.select_altitude_difference(&s));
                    d(&mut o, r2.glide_angle_ground());
                    d(&mut o, r2.destination_angle_ground());
                    }
                    let mut st = AircraftState::blank();
                    st.altitude = alt;
                    st.g_load = gload;
                    st.netto_vario = netto;
                    st.wind = wind;
                    d(&mut o, p.speed_to_fly_state(&st, &r, block));
                    d(&mut o, p.speed_to_fly_state(&st, &r2, !block));
                    d(&mut o, p.get_risk_mc(rh, rg));
                    d(&mut o, p.sink_rate_n(v, gload));
                    d(&mut o, p.get_ld_over_ground_track(track, bw));
                    d(&mut o, p.get_best_glide_ratio_speed(bwb));
                    d(&mut o, p.get_wing_area());
                    d(&mut o, p.get_reference_mass());
                    d(&mut o, p.get_dry_mass());
                    d(&mut o, p.get_empty_mass());
                    d(&mut o, p.get_crew_mass());
                    p.set_bugs(bugs2);
                    d(&mut o, p.get_v_min());
                    d(&mut o, p.get_s_min());
                    d(&mut o, p.get_best_ld());
                    d(&mut o, p.get_v_best_ld());
                    p.set_ballast(ballast2);
                    d(&mut o, p.get_ballast_litres());
                    d(&mut o, p.get_v_min());
                    d(&mut o, p.get_best_ld());
                    p.set_ballast_litres(litres);
                    d(&mut o, p.get_ballast());
                    d(&mut o, p.get_s_min());
                }
            }

            "gluestate" => {
                let vecdist = a.n();
                let vecbearing = a.a();
                let elev = a.n();
                let min_h = a.n();
                let time = a.n();
                let lat = a.n();
                let lon = a.n();
                let alt = a.n();
                let wind = a.wind();
                let sink = a.n();
                let tp = FakeTaskPoint {
                    vec: GeoVector::new(vecdist, vecbearing),
                    elev,
                };
                let mut ac = AircraftState::blank();
                ac.time = TimeStamp::new(time);
                ac.location = GeoPoint::new(Angle::native(lon), Angle::native(lat));
                ac.altitude = alt;
                ac.wind = wind;
                let s = make_settings(true);
                let p = make_polar(1.5, 1.0, 0.0);
                let gs = GlideState::remaining(&tp, &ac, min_h);
                d(&mut o, gs.vector.distance);
                d(&mut o, gs.vector.bearing.native_value());
                d(&mut o, gs.min_arrival_altitude);
                d(&mut o, gs.altitude_difference);
                d(&mut o, gs.head_wind);
                out_rs(
                    &mut o,
                    glide_solution_remaining_point(&tp, &ac, &s, &p, min_h),
                );
                out_rs(&mut o, glide_solution_sink(&tp, &ac, &s, &p, sink));
            }

            "tasksolution" => {
                let lon1 = a.a();
                let lat1 = a.a();
                let lon2 = a.a();
                let lat2 = a.a();
                let target_elev = a.n();
                let altitude = a.n();
                let wind = a.wind();
                let mc = a.n();
                let flag = a.i() != 0;
                let s = make_settings(flag);
                let p = make_polar(mc, 1.0, 0.0);
                let from = GeoPoint::new(lon1, lat1);
                let to = GeoPoint::new(lon2, lat2);
                out_rs(
                    &mut o,
                    glide_solution_remaining_geo(from, to, target_elev, altitude, wind, &s, &p),
                );
            }

            "gradient" => {
                for _ in 0..3 {
                    let dd = a.n();
                    let g = angle_to_gradient(dd);
                    d(&mut o, g);
                    b(&mut o, gradient_valid(g));
                }
            }

            "aircraft" => {
                let time = a.n();
                let lat = a.n();
                let lon = a.n();
                let alt = a.n();
                let wbf = a.n();
                let agl = a.n();
                let gs = a.n();
                let tas = a.n();
                let vario = a.n();
                let netto = a.n();
                let track = a.a();
                let gload = a.n();
                let wind = a.wind();
                let flying = a.n() != 0.0;
                let dt: FloatDuration = a.f();
                let mut ac = AircraftState::blank();
                ac.time = TimeStamp::new(time);
                ac.location = GeoPoint::new(Angle::native(lon), Angle::native(lat));
                ac.altitude = alt;
                ac.working_band_fraction = wbf;
                ac.altitude_agl = agl;
                ac.ground_speed = gs;
                ac.true_airspeed = tas;
                ac.vario = vario;
                ac.netto_vario = netto;
                ac.track = track;
                ac.g_load = gload;
                ac.wind = wind;
                ac.flying = flying;
                b(&mut o, ac.has_time());
                ac.reset_time();
                b(&mut o, ac.has_time());
                ac.reset();
                b(&mut o, ac.has_time());
                ac.time = TimeStamp::new(time);
                ac.location = GeoPoint::new(Angle::native(lon), Angle::native(lat));
                ac.altitude = alt;
                ac.working_band_fraction = wbf;
                ac.altitude_agl = agl;
                ac.ground_speed = gs;
                ac.true_airspeed = tas;
                ac.vario = vario;
                ac.netto_vario = netto;
                ac.track = track;
                ac.g_load = gload;
                ac.wind = wind;
                ac.flying = flying;
                let pred = ac.get_predicted_state(dt);
                d(&mut o, pred.location.longitude.native_value());
                d(&mut o, pred.location.latitude.native_value());
                d(&mut o, pred.altitude);
                d(&mut o, pred.time.to_duration());
                d(&mut o, pred.track.native_value());
                d(&mut o, pred.ground_speed);
            }

            "tracehistory" => {
                let clock = a.n();
                let brutto = a.n();
                let netto = a.n();
                let basic = MoreData {
                    brutto_vario: brutto,
                    netto_vario: netto,
                    clock: TimeStamp::new(clock),
                };
                let mut th = TraceHistory::new();
                th.append(&basic);
                d(&mut o, th.brutto_vario.last());
                d(&mut o, th.netto_vario.last());
                u(&mut o, th.vario_available.to_integer() as u32);
                b(&mut o, th.vario_available.is_valid());
                u(&mut o, TraceVariableHistory::capacity() as u32);
                b(&mut o, th.brutto_vario.is_empty());
                th.clear();
                b(&mut o, th.brutto_vario.is_empty());
                u(&mut o, th.vario_available.to_integer() as u32);
            }

            "tracehistory2" => {
                let n = a.u();
                let mut h = TraceVariableHistory::new();
                h.clear();
                for _ in 0..n {
                    let op = a.i();
                    let val = a.n();
                    if op == 0 || h.is_empty() {
                        h.push(val);
                    } else if op == 1 {
                        d(&mut o, h.shift());
                    } else if op == 2 {
                        d(&mut o, h.pop());
                    } else {
                        d(&mut o, h.peek());
                        d(&mut o, h.last());
                    }
                    u(&mut o, h.len() as u32);
                    b(&mut o, h.is_empty());
                }
                let v1 = Validity::from(TimeStamp::new(a.n()));
                u(&mut o, v1.to_integer() as u32);
                b(&mut o, v1.is_valid());
            }

            "aircraftstatefilter2" => {
                let cutoff = a.n();
                let dt = a.n();
                let t1 = a.n();
                let mut st = [[0.0f64; 6]; 3];
                for row in st.iter_mut() {
                    for v in row.iter_mut() {
                        *v = a.n();
                    }
                }
                let in_time = a.n();
                let s1 = make_state(t1, st[0][0], st[0][1], st[0][2], st[0][3], st[0][4], st[0][5]);
                let s2 = make_state(t1 + dt, st[1][0], st[1][1], st[1][2], st[1][3], st[1][4], st[1][5]);
                let s3 = make_state(t1 + 2.0 * dt, st[2][0], st[2][1], st[2][2], st[2][3], st[2][4], st[2][5]);
                let mut f = AircraftStateFilter::new();
                b(&mut o, f.design(cutoff));
                f.reset(&s1);
                for s in [&s1, &s2, &s3] {
                    f.update(s);
                    d(&mut o, f.get_speed());
                    d(&mut o, f.get_bearing().native_value());
                    d(&mut o, f.get_climb_rate());
                    let pr = f.get_predicted_state(in_time);
                    d(&mut o, pr.location.longitude.native_value());
                    d(&mut o, pr.location.latitude.native_value());
                    d(&mut o, pr.altitude);
                    d(&mut o, pr.ground_speed);
                    d(&mut o, pr.vario);
                }
            }

            "aircraftstatefilter" => {
                let cutoff = a.n();
                let dt = a.n();
                let t1 = a.n();
                let lat1 = a.n();
                let lon1 = a.n();
                let alt1 = a.n();
                let gs1 = a.n();
                let track1 = a.n();
                let vario1 = a.n();
                let lat2 = a.n();
                let lon2 = a.n();
                let alt2 = a.n();
                let gs2 = a.n();
                let track2 = a.n();
                let vario2 = a.n();
                let lat3 = a.n();
                let lon3 = a.n();
                let alt3 = a.n();
                let gs3 = a.n();
                let track3 = a.n();
                let vario3 = a.n();
                let s1 = make_state(t1, lat1, lon1, alt1, gs1, track1, vario1);
                let s2 = make_state(t1 + dt, lat2, lon2, alt2, gs2, track2, vario2);
                let s3 = make_state(t1 + 2.0 * dt, lat3, lon3, alt3, gs3, track3, vario3);
                let mut f = AircraftStateFilter::with_cutoff_wavelength(cutoff);
                f.reset(&s1);
                for s in [&s1, &s2, &s3] {
                    f.update(s);
                    d(&mut o, f.get_speed());
                    d(&mut o, f.get_bearing().native_value());
                    d(&mut o, f.get_climb_rate());
                    b(&mut o, s.has_time());
                }
            }

            "thermalslice" => {
                let wt = a.n();
                let wn = a.n();
                let n = a.n();
                let time = a.n();
                let dt = a.n();
                let ot = a.n();
                let on = a.n();
                let on_time = a.n();
                let dh = a.n();
                let mut s = ThermalSlice {
                    w_t: wt,
                    w_n: wn,
                    n,
                    time,
                    dt,
                };
                let other = ThermalSlice {
                    w_t: ot,
                    w_n: on,
                    n: 1.0,
                    time: on_time,
                    dt: on_time,
                };
                out_slice(&mut o, &s);
                b(&mut o, s.occupied());
                s.merge(&other);
                out_slice(&mut o, &s);
                s.update(&other, dh);
                out_slice(&mut o, &s);
                s.reset();
                out_slice(&mut o, &s);
                b(&mut o, s.occupied());
            }

            "thermalband" => {
                let hmin = a.n();
                let dh = a.n();
                let mut band = ThermalBand::new();
                band.h_min = hmin;
                band.dh = dh;
                band.slices.clear();
                for _ in 0..8 {
                    band.slices.push(read_slice(&mut a));
                }
                let uw_t = a.n();
                let un = a.n();
                let uw_n = a.n();
                let utime = a.n();
                let udt = a.n();
                let high = a.n();
                let low = a.n();
                last_other = (high, low);
                let s2 = ThermalSlice {
                    w_t: uw_t,
                    w_n: uw_n,
                    n: un,
                    time: utime,
                    dt: udt,
                };
                d(&mut o, band.get_floor());
                d(&mut o, band.get_ceiling());
                d(&mut o, band.get_spacing());
                b(&mut o, band.valid());
                u(&mut o, band.size());
                u(&mut o, ThermalBand::max_size() as u32);
                b(&mut o, band.empty());
                d(&mut o, band.get_max_n());
                d(&mut o, band.get_time_elapsed());
                d(&mut o, band.get_max_w());
                d(&mut o, band.get_slice_center(3));
                d(&mut o, band.get_slice_height(3));
                d(&mut o, band.get_slice(3).w_t);
                b(&mut o, band.occupied(3));
                band.slices[2].update(&s2, dh);
                d(&mut o, band.get_slice(2).w_t);
                d(&mut o, band.get_slice(2).n);
                band.decimate(true);
                u(&mut o, band.size());
                d(&mut o, band.get_slice(1).w_t);
                let mut other = ThermalBand::new();
                other.h_min = low;
                other.dh = high - low;
                other.slices.clear();
                let mut os = ThermalSlice::new();
                os.reset();
                other.slices.push(os);
                band.check_expand(&other, true);
                d(&mut o, band.h_min);
                d(&mut o, band.dh);
                u(&mut o, band.size());
                let last = band.size() - 1;
                d(&mut o, band.get_slice_center(last));
                b(&mut o, band.occupied(band.size() + 2));
                band.update(last);
                d(&mut o, band.get_slice(last).w_t);
                let mut one = ThermalBand::new();
                one.h_min = low;
                one.dh = 1.0;
                one.slices.clear();
                one.slices.push(ThermalSlice::new());
                one.update(0);
                d(&mut o, one.get_slice(0).w_t);
            }

            "thermalencounterband" => {
                let mut tv = [0.0; 6];
                let mut hv = [0.0; 6];
                for i in 0..6 {
                    tv[i] = a.n();
                    hv[i] = a.n();
                }
                let mut band = ThermalEncounterBand::new(); // = C++ Reset(), wie DerivedInfo::Reset
                for i in 0..6 {
                    band.add_sample(TimeStamp::new(tv[i]), hv[i]);
                    d(&mut o, band.band.h_min);
                    d(&mut o, band.band.get_max_w());
                    u(&mut o, band.band.size());
                    d(&mut o, band.band.get_time_elapsed());
                    b(&mut o, band.band.valid());
                }
                band.add_sample(TimeStamp::new(tv[5] + 100.0), hv[0] + 5000.0);
                d(&mut o, band.band.h_min);
                d(&mut o, band.band.dh);
                u(&mut o, band.band.size());
            }

            "thermalencountercollection" => {
                let mut as_ = [ThermalSlice::new(); 8];
                let mut bs = [ThermalSlice::new(); 4];
                for s in &mut as_ {
                    *s = read_slice(&mut a);
                }
                for s in &mut bs {
                    *s = read_slice(&mut a);
                }
                let mergeheight = a.n();
                let mergetime = a.n();
                let mut band_a = ThermalBand::new();
                band_a.h_min = mergeheight;
                band_a.dh = 100.0;
                band_a.slices.clear();
                for s in as_ {
                    band_a.slices.push(s);
                }
                let mut band_b = ThermalBand::new();
                band_b.h_min = mergeheight;
                band_b.dh = 100.0;
                band_b.slices.clear();
                for mut s in bs {
                    s.time += mergetime;
                    s.dt += mergetime;
                    band_b.slices.push(s);
                }
                let mut coll = ThermalEncounterCollection::new();
                coll.band = band_a;
                coll.merge(&band_b);
                u(&mut o, coll.band.size());
                d(&mut o, coll.band.get_max_w());
                d(&mut o, coll.band.get_time_elapsed());
                d(&mut o, coll.band.get_floor());
                d(&mut o, coll.band.get_ceiling());
                d(&mut o, coll.band.get_slice(0).w_t);
                d(&mut o, coll.band.get_slice(0).n);
                d(&mut o, coll.band.get_slice(1).w_t);
                d(&mut o, coll.band.get_slice(1).n);
            }

            "thermalcoll2" => {
                let na = a.u();
                let nb = a.u();
                let ha = a.n();
                let hb = a.n();
                let dha = a.n();
                let dhb = a.n();
                let mut band_a = ThermalBand::new();
                let mut band_b = ThermalBand::new();
                band_a.h_min = ha;
                band_a.dh = dha;
                band_a.slices.clear();
                band_b.h_min = hb;
                band_b.dh = dhb;
                band_b.slices.clear();
                for _ in 0..na {
                    band_a.slices.push(read_slice(&mut a));
                }
                for _ in 0..nb {
                    band_b.slices.push(read_slice(&mut a));
                }
                let mut coll = ThermalEncounterCollection::new();
                coll.band = band_a;
                coll.merge(&band_b);
                for rep in 0..2 {
                    u(&mut o, coll.band.size());
                    d(&mut o, coll.band.get_floor());
                    d(&mut o, coll.band.get_spacing());
                    for i in 0..coll.band.size() {
                        d(&mut o, coll.band.get_slice(i).w_t);
                        d(&mut o, coll.band.get_slice(i).n);
                        d(&mut o, coll.band.get_slice(i).time);
                    }
                    if rep == 0 {
                        coll.merge(&band_b);
                    }
                }
                coll.reset();
                u(&mut o, coll.band.size());
                b(&mut o, coll.band.empty());
            }

            "dijkstra" => {
                let s0 = a.u();
                let i0 = a.u();
                let s1 = a.u();
                let i1 = a.u();
                let v1 = a.u();
                let s2 = a.u();
                let i2 = a.u();
                let v2 = a.u();
                let s3 = a.u();
                let i3 = a.u();
                let v3 = a.u();
                let s4 = a.u();
                let i4 = a.u();
                let v4 = a.u();
                let mut dd = Dijkstra::<ScanTaskPoint, u32>::new();
                let start = ScanTaskPoint::new(s0, i0);
                let anode = ScanTaskPoint::new(s1, i1);
                let bnode = ScanTaskPoint::new(s2, i2);
                let cnode = ScanTaskPoint::new(s3, i3);
                let dnode = ScanTaskPoint::new(s4, i4);
                dd.link(start, start, 0);
                dd.link(anode, start, v1);
                dd.link(bnode, start, v2);
                dd.link(cnode, anode, v3);
                dd.link(dnode, bnode, v4);
                u(&mut o, dd.get_queue_size() as u32);
                b(&mut o, dd.is_empty());
                u(&mut o, dd.get_predecessor(anode).key());
                let p1 = dd.pop();
                u(&mut o, p1.key());
                let p2 = dd.pop();
                u(&mut o, p2.key());
                b(&mut o, dd.is_empty());
                u(&mut o, dd.get_predecessor(cnode).key());
                u(&mut o, dd.get_predecessor(dnode).key());
                dd.clear();
                dd.set_current_value(0);
                dd.link(start, start, 0);
                dd.link(anode, start, v1);
                dd.link(bnode, start, v2);
                dd.link(cnode, anode, v3);
                dd.link(dnode, bnode, v4);
                u(&mut o, dd.get_queue_size() as u32);
                u(&mut o, dd.pop().key());
                u(&mut o, dd.get_predecessor(start).key());
            }

            "navdijkstra" => {
                let stages = a.u();
                let mut nav = NavDijkstra::new(stages, TestNavHooks { stages, mode: 0 });
                nav.link_start(ScanTaskPoint::new(0, 0), 0);
                let result = nav.distance_general(20);
                u(&mut o, result as u32);
                for i in 0..4 {
                    u(&mut o, nav.solution[i]);
                }
                let last = ScanTaskPoint::new(stages - 1, nav.solution[(stages - 1) as usize]);
                u(&mut o, nav.find_stage(last, 1).key());
                u(&mut o, nav.find_start(last).key());
                b(&mut o, nav.is_final(last));
                let _ = SolverResult::VALID;
            }

            "dijkstra2" => {
                let k = a.u();
                let mut dd = Dijkstra::<ScanTaskPoint, u32>::new();
                dd.reserve(8);
                for _ in 0..k {
                    let kind = a.u();
                    let s0 = a.u();
                    let i0 = a.u();
                    let s1 = a.u();
                    let i1 = a.u();
                    let v = a.u();
                    let node = ScanTaskPoint::new(s0, i0);
                    let parent = ScanTaskPoint::new(s1, i1);
                    if kind == 0 {
                        b(&mut o, dd.link(node, parent, v));
                    } else if dd.is_empty() {
                        u(&mut o, 4294967295);
                    } else {
                        let popped = dd.pop();
                        u(&mut o, popped.key());
                        u(&mut o, dd.get_predecessor(popped).key());
                        u(&mut o, dd.get_queue_size() as u32);
                    }
                }
                u(&mut o, dd.get_predecessor(ScanTaskPoint::new(31, 65535)).key());
                u(&mut o, dd.get_edge_map().len() as u32);
                u(&mut o, dd.insertion_log().len() as u32);
            }

            "scanpt" => {
                let s0 = a.u();
                let i0 = a.u();
                let j = a.u();
                let mut p = ScanTaskPoint::new(s0, i0);
                b(&mut o, p.is_first());
                p.set_point_index(j);
                u(&mut o, p.key());
                p.increment_point_index();
                u(&mut o, p.key());
            }

            "navdijkstra2" => {
                let stages = a.u();
                let mode = a.u();
                let steps = a.u();
                let mut nav = NavDijkstra::new(stages, TestNavHooks { stages, mode });
                nav.set_stage_count(stages);
                if mode != 2 {
                    nav.link_start(ScanTaskPoint::new(0, 0), 0);
                }
                let result = nav.distance_general(steps);
                u(&mut o, result as u32);
                for i in 0..4 {
                    u(&mut o, nav.get_solution()[i]);
                }
            }

            "glidemisc2" => {
                let mc = a.n();
                let mask = a.u();
                let hw = a.n();
                let mc2 = a.n();
                let vmax = a.n();
                let dist = a.n();
                let bearing = a.a();
                let htarget = a.n();
                let alt = a.n();
                let wind = a.wind();
                let v = a.n();
                let vlow = a.n();
                let cv1 = a.n();
                let cv2 = a.n();
                let cv3 = a.n();
                let cw1 = a.n();
                let cw2 = a.n();
                let cw3 = a.n();
                let upd = mask & 1 != 0;
                let mut p = make_polar(mc, 1.0, 0.0);
                p.set_reference_mass(p.get_reference_mass() * 1.1, upd);
                p.set_empty_mass(p.get_empty_mass() + 5.0, upd);
                p.set_crew_mass(p.get_crew_mass() + 3.0, upd);
                p.set_coefficients(p.get_coefficients(), upd);
                p.set_v_max(vmax, upd);
                d(&mut o, p.get_v_max());
                d(&mut o, p.get_s_max());
                d(&mut o, p.get_v_min());
                d(&mut o, p.get_s_min());
                d(&mut o, p.get_total_mass());
                p.set_reference_mass(p.get_reference_mass(), true);
                d(&mut o, p.get_v_max());
                d(&mut o, p.get_v_min());
                d(&mut o, p.get_best_glide_ratio_speed(hw));
                if mask & 4 != 0 {
                    p.set_invalid();
                }
                p.set_mc(mc2);
                d(&mut o, p.get_mc());
                d(&mut o, p.get_inv_mc());
                b(&mut o, p.is_valid());
                if p.is_valid() {
                    d(&mut o, p.get_v_best_ld());
                    d(&mut o, p.get_best_ld());
                }
                let s = make_settings(mask & 8 != 0);
                let pm = make_polar(if mask & 16 != 0 { 0.0 } else { mc2.abs() }, 1.0, 0.0);
                let mac = MacCready::new_with_settings(&s, &pm);
                let task = GlideState::new(GeoVector::new(dist, bearing), htarget, alt, wind);
                out_rs(&mut o, mac.solve_glide(&task, v, true));
                let mut p2 = make_polar(mc2.abs(), 1.0, 0.0);
                p2.set_v_max(vlow, true);
                b(&mut o, p2.is_valid());
                let mut pw = make_polar(0.0, 1.0, 0.0);
                pw.set_coefficients(PolarCoefficients::from_3vw(cv1, cv2, cv3, cw1, cw2, cw3), true);
                b(&mut o, pw.is_valid());
                if pw.is_valid() {
                    d(&mut o, pw.get_v_min());
                    d(&mut o, pw.get_v_max());
                    d(&mut o, pw.get_v_best_ld());
                    d(&mut o, pw.get_best_ld());
                    d(&mut o, pw.get_best_glide_ratio_speed(hw));
                    d(&mut o, pw.get_best_glide_ratio_speed(-pw.get_coefficients().b / (2.0 * pw.get_coefficients().a)));
                }
                if pm.get_mc() <= 0.0 {
                    out_rs(&mut o, mac.optimise_glide(&task, true));
                    out_rs(&mut o, mac.optimise_glide(&task, false));
                }
            }

            "glideadd" => {
                let mut rr = [GlideResult::blank(), GlideResult::blank()];
                for r in rr.iter_mut() {
                    r.validity = match a.u() {
                        0 => engine_glide::glide_solvers::glide_result::Validity::OK,
                        1 => engine_glide::glide_solvers::glide_result::Validity::WIND_EXCESSIVE,
                        2 => engine_glide::glide_solvers::glide_result::Validity::MACCREADY_INSUFFICIENT,
                        _ => engine_glide::glide_solvers::glide_result::Validity::NO_SOLUTION,
                    };
                    r.vector = GeoVector::new(a.n(), Angle::native(a.n()));
                    r.min_arrival_altitude = a.n();
                    r.altitude_difference = a.n();
                    r.pure_glide_min_arrival_altitude = a.n();
                    r.pure_glide_altitude_difference = a.n();
                    r.pure_glide_height = a.n();
                    r.height_glide = a.n();
                    r.height_climb = a.n();
                    r.time_elapsed = a.n();
                    r.time_virtual = a.n();
                    r.v_opt = a.n();
                    r.effective_wind_speed = a.n();
                    r.effective_wind_angle = Angle::native(a.n());
                }
                let [mut r1, r2] = rr;
                r1.add(&r2);
                d(&mut o, r1.vector.distance);
                d(&mut o, r1.min_arrival_altitude);
                d(&mut o, r1.altitude_difference);
                d(&mut o, r1.pure_glide_min_arrival_altitude);
                d(&mut o, r1.pure_glide_altitude_difference);
                d(&mut o, r1.pure_glide_height);
                d(&mut o, r1.height_glide);
                d(&mut o, r1.height_climb);
                d(&mut o, r1.time_elapsed);
                d(&mut o, r1.time_virtual);
                u(&mut o, r1.validity as u32);
                r1.calc_deferred();
                d(&mut o, r1.cruise_track_bearing.native_value());
            }

            "tasksolution2" => {
                let dist = a.n();
                let bearing = a.a();
                let dist2 = a.n();
                let bearing2 = a.a();
                let elev = a.n();
                let min_h = a.n();
                let alt = a.n();
                let wind = a.wind();
                let mc = a.n();
                let s = make_settings(true);
                let p = make_polar(mc, 1.0, 0.0);
                let tp = FakeOrdered {
                    planned: GeoVector::new(dist, bearing),
                    travelled: GeoVector::new(dist2, bearing2),
                    elev,
                };
                let mut ac = AircraftState::blank();
                ac.altitude = alt;
                ac.wind = wind;
                out_rs(&mut o, glide_solution_planned(&tp, &ac, &s, &p, min_h));
                out_rs(&mut o, glide_solution_travelled(&tp, &ac, &s, &p, min_h));
            }

            _ => panic!("unbekannter Befehl: {}", cmd),
        }

        println!("{} {}", cmd, o.join(" "));
    }
}
