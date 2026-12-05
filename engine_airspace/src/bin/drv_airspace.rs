// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber zu vergleich/drv_airspace.cpp: gleiches Zeilenprotokoll, Gleitkommazahlen als Hex der Bits.

use basis_core::AtmosphericPressure;
use engine_airspace::abstract_airspace::{altitude_state, AbstractAirspace, AirspaceIntersectionVector, Shape};
use engine_airspace::airspace::{Airspace, AirspacePtr};
use engine_airspace::altitude::AirspaceAltitude;
use engine_airspace::class::AirspaceClass;
use engine_airspace::intercept_solution::AirspaceInterceptSolution;
use engine_airspace::intersect_sort::AirspaceIntersectSort;
use engine_airspace::predicate::{
    airspace_predicate_true, make_and_predicate, AirspacePredicateHeightRange,
    AirspacePredicateHeightRangeExcludeTwo, OutsideAirspacePredicate,
};
use engine_airspace::radio_frequency::RadioFrequency;
use engine_airspace::sorter::{filter_airspaces, AirspaceFilterData, AirspaceSelectInfo};
use engine_airspace::soonest::find_soonest_airspace;
use engine_airspace::tristate::TriState;
use engine_airspace::visitor::{AirspaceIntersectionVisitor, AirspaceVisitor, IntersectionVisitorBase};
use engine_airspace::{AirspaceActivity, AirspaceAircraftPerformance, Airspaces};
use basis_core::TimeStamp;
use engine_airspace::airspaces_terrain::{RasterTerrain, TerrainHeight};
use engine_airspace::serial::Serial;
use engine_airspace::{AirspaceWarningConfig, AirspaceWarningManager};
use engine_glide::glide_solvers::glide_result::Validity;
use engine_glide::{AircraftState, AircraftStateFilter, GlidePolar, GlideResult};
use engine_task::stats::task_stats::TaskStats;
use geo_core::{AGeoPoint, AltitudeReference, GeoPoint};
use math_core::Angle;
use std::cell::RefCell;
use std::io::{self, BufRead, Write};
use std::rc::Rc;

fn hx(x: f64) -> String {
    format!("{:016x}", x.to_bits())
}

fn hex_to_double(s: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(s, 16).unwrap())
}

struct Args<'a> {
    it: std::str::SplitWhitespace<'a>,
}

impl<'a> Args<'a> {
    fn n(&mut self) -> f64 {
        hex_to_double(self.it.next().unwrap())
    }
    fn i(&mut self) -> i32 {
        self.it.next().unwrap().parse().unwrap()
    }
    fn s(&mut self) -> String {
        self.it.next().unwrap().to_string()
    }
    fn gp(&mut self) -> GeoPoint {
        let lon = self.n();
        let lat = self.n();
        GeoPoint::new(Angle::native(lon), Angle::native(lat))
    }
    fn st(&mut self) -> AircraftState {
        let mut s = AircraftState::blank();
        s.location = self.gp();
        s.altitude = self.n();
        s.altitude_agl = self.n();
        s.working_band_fraction = self.n();
        s
    }
    fn u(&mut self) -> u32 {
        self.it.next().unwrap().parse().unwrap()
    }
    fn fs(&mut self) -> AircraftState {
        let mut s = AircraftState::blank();
        s.location = self.gp();
        s.altitude = self.n();
        s.altitude_agl = self.n();
        s.working_band_fraction = self.n();
        s.time = TimeStamp::new(self.n());
        s.ground_speed = self.n();
        s.track = Angle::native(self.n());
        s.vario = self.n();
        s
    }
    fn wpolar(&mut self) -> GlidePolar {
        let inv = self.i();
        let mc = self.n();
        let bugs = self.n();
        let ballast = self.n();
        if inv != 0 {
            GlidePolar::invalid()
        } else {
            GlidePolar::new(mc, bugs, ballast)
        }
    }
    #[allow(clippy::field_reassign_with_default)] // Ablauf wie C++
    fn wcfg(&mut self) -> AirspaceWarningConfig {
        let mut c = AirspaceWarningConfig::default();
        c.warning_time = self.u();
        c.repetitive_sound = self.i() != 0;
        c.acknowledgement_time = self.u();
        c.altitude_warning_margin = self.u();
        let bits = self.s();
        for (k, ch) in bits.bytes().enumerate().take(c.class_warnings.len()) {
            c.class_warnings[k] = ch == b'1';
        }
        c
    }
    fn wgr(&mut self) -> GlideResult {
        let mut r = GlideResult::blank();
        r.validity = match self.i() {
            0 => Validity::OK,
            1 => Validity::WIND_EXCESSIVE,
            2 => Validity::MACCREADY_INSUFFICIENT,
            _ => Validity::NO_SOLUTION,
        };
        r.time_elapsed = self.n();
        r.height_climb = self.n();
        r.height_glide = self.n();
        r.vector.distance = self.n();
        r.vector.bearing = Angle::zero();
        r
    }
    fn perf(&mut self) -> AirspaceAircraftPerformance {
        let mut p = AirspaceAircraftPerformance::simple();
        p.vertical_tolerance = self.n();
        p.cruise_speed = self.n();
        p.cruise_descent = self.n();
        p.descent_rate = self.n();
        p.climb_rate = self.n();
        p.max_speed = self.n();
        p
    }
    fn alt(&mut self) -> AirspaceAltitude {
        let r = self.i();
        let reference = match r {
            0 => AltitudeReference::AGL,
            1 => AltitudeReference::MSL,
            _ => AltitudeReference::STD,
        };
        AirspaceAltitude {
            reference,
            altitude: self.n(),
            flight_level: self.n(),
            altitude_above_terrain: self.n(),
        }
    }
}

fn act(code: i32) -> AirspaceActivity {
    let mut a = AirspaceActivity::new();
    if code == 100 {
        a.set_weekdays();
    } else if code == 101 {
        a.set_weekend();
    } else {
        a = AirspaceActivity::from_day_of_week(code as i8);
    }
    a
}

type Pool = Vec<(i32, AirspacePtr)>;

fn id_of(pool: &Pool, p: &AirspacePtr) -> i32 {
    pool.iter().find(|(_, q)| Rc::ptr_eq(p, q)).unwrap().0
}

fn get(pool: &Pool, id: i32) -> AirspacePtr {
    pool.iter().find(|(i, _)| *i == id).unwrap().1.clone()
}

fn ids(out: &mut Vec<String>, pool: &Pool, v: &[Airspace]) {
    out.push(v.len().to_string());
    for i in v {
        out.push(id_of(pool, i.get_airspace()).to_string());
    }
}

fn og(out: &mut Vec<String>, p: &GeoPoint) {
    out.push(hx(p.longitude.native_value()));
    out.push(hx(p.latitude.native_value()));
}

fn ovec(out: &mut Vec<String>, v: &AirspaceIntersectionVector) {
    out.push(v.len().to_string());
    for i in v {
        og(out, &i.0);
        og(out, &i.1);
    }
}

fn osol(out: &mut Vec<String>, s: &AirspaceInterceptSolution) {
    if !s.is_valid() {
        out.push("0".into());
        return;
    }
    out.push("1".into());
    og(out, &s.location);
    out.push(hx(s.distance));
    out.push(hx(s.altitude));
    out.push(hx(s.elapsed_time));
}

fn conv(a: &AbstractAirspace) -> String {
    match a.is_convex {
        TriState::False => "0",
        TriState::True => "1",
        TriState::Unknown => "2",
    }
    .into()
}

fn b(out: &mut Vec<String>, x: bool) {
    out.push((x as u8).to_string());
}

struct RecVisitor {
    base: IntersectionVisitorBase,
    state: AircraftState,
    perf: AirspaceAircraftPerformance,
    pool: Pool,
    out: Vec<String>,
    n: i32,
}

impl AirspaceVisitor for RecVisitor {
    fn visit(&mut self, airspace: AirspacePtr) {
        self.n += 1;
        let id = id_of(&self.pool, &airspace);
        self.out.push(id.to_string());
        self.out.push(self.base.intersections.len().to_string());
        let mut o = std::mem::take(&mut self.out);
        for i in &self.base.intersections {
            og(&mut o, &i.0);
            og(&mut o, &i.1);
        }
        let s = self.base.intercept(&airspace.borrow(), &self.state, &self.perf);
        if !s.is_valid() {
            o.push("0".into());
        } else {
            o.push("1".into());
            og(&mut o, &s.location);
            o.push(hx(s.distance));
            o.push(hx(s.altitude));
            o.push(hx(s.elapsed_time));
        }
        self.out = o;
    }
}

impl AirspaceIntersectionVisitor for RecVisitor {
    fn base(&mut self) -> &mut IntersectionVisitorBase {
        &mut self.base
    }
}

fn pred(a: &mut Args) -> Box<dyn Fn(&AbstractAirspace) -> bool> {
    match a.i() {
        1 => {
            let lo = a.n();
            let hi = a.n();
            let p = AirspacePredicateHeightRange::new(lo, hi);
            Box::new(move |t| p.call(t))
        }
        2 => {
            let g = a.gp();
            let alt = a.n();
            let p = OutsideAirspacePredicate::new(AGeoPoint::new(g, alt));
            Box::new(move |t| p.call(t))
        }
        3 => {
            let lo = a.n();
            let hi = a.n();
            let p1 = a.gp();
            let a1 = a.n();
            let p2 = a.gp();
            let a2 = a.n();
            let p = AirspacePredicateHeightRangeExcludeTwo::new(lo, hi, AGeoPoint::new(p1, a1), AGeoPoint::new(p2, a2));
            Box::new(move |t| p.call(t))
        }
        4 => {
            let lo = a.n();
            let hi = a.n();
            let g = a.gp();
            let alt = a.n();
            let h = AirspacePredicateHeightRange::new(lo, hi);
            let o = OutsideAirspacePredicate::new(AGeoPoint::new(g, alt));
            Box::new(make_and_predicate(move |t: &AbstractAirspace| h.call(t), move |t: &AbstractAirspace| o.call(t)))
        }
        _ => Box::new(airspace_predicate_true),
    }
}

fn common(a: &mut Args, p: AbstractAirspace, id: i32, as_: &mut Airspaces, pool: &mut Pool) {
    let mut p = p;
    let name = a.s();
    let cls = a.i();
    let typ = a.i();
    let base = a.alt();
    let top = a.alt();
    let days = a.i();
    p.set_properties(
        name,
        AirspaceClass::from_u8(cls as u8).unwrap(),
        AirspaceClass::from_u8(typ as u8).unwrap(),
        base,
        top,
    );
    p.set_days(act(days));
    let ptr: AirspacePtr = Rc::new(RefCell::new(p));
    pool.retain(|(i, _)| *i != id);
    pool.push((id, ptr.clone()));
    as_.add(ptr);
}

// ---- w5.2: Warnmanager / Leistungsmodell / Gelaende ----
fn pcfg(o: &mut Vec<String>, c: &AirspaceWarningConfig) {
    o.push(c.warning_time.to_string());
    b(o, c.repetitive_sound);
    o.push(c.acknowledgement_time.to_string());
    o.push(c.altitude_warning_margin.to_string());
    let bits: String = c.class_warnings.iter().map(|x| if *x { '1' } else { '0' }).collect();
    o.push(bits);
}

fn wl(o: &mut Vec<String>, m: &AirspaceWarningManager, changed: bool, s0: Serial, pool: &Pool) {
    b(o, changed);
    b(o, s0 != m.get_serial());
    b(o, m.empty());
    o.push(m.size().to_string());
    for w in m.iter() {
        o.push(id_of(pool, &w.get_airspace_ptr()).to_string());
        o.push(hx(w.get_airspace().get_base().altitude));
        o.push((w.get_warning_state() as u8).to_string());
        o.push((w.get_state_last() as u8).to_string());
        osol(o, w.get_solution());
        o.push(w.acktime_warning().to_string());
        o.push(w.acktime_inside().to_string());
        o.push(w.debounce_time().to_string());
        b(o, w.get_ack_day());
        b(o, w.is_active());
        b(o, w.expired_last());
        b(o, w.is_ack_expired());
        b(o, w.is_warning());
        b(o, w.is_inside());
    }
    o.push(";".into());
    let mut ord: Vec<&(i32, AirspacePtr)> = pool.iter().collect();
    ord.sort_by_key(|x| x.0);
    for kv in ord {
        o.push(format!("{}{}", m.is_active(&kv.1) as u8, m.get_ack_day(&kv.1) as u8));
    }
}

fn perfout(o: &mut Vec<String>, p: &AirspaceAircraftPerformance) {
    o.push(hx(p.get_cruise_speed()));
    o.push(hx(p.get_cruise_descent()));
    o.push(hx(p.get_descent_rate()));
    o.push(hx(p.get_climb_rate()));
    o.push(hx(p.get_max_speed()));
    o.push(hx(p.vertical_tolerance));
}

// Gleiche synthetische Hoehenfunktion wie ref/terrain_stub/Terrain/RasterTerrain.hpp
struct SynthTerrain {
    mode: i32,
}

impl RasterTerrain for SynthTerrain {
    fn get_terrain_height(&self, location: &GeoPoint) -> TerrainHeight {
        let a = (location.longitude.native_value() * 1e5).floor() as i64;
        let bb = (location.latitude.native_value() * 1e5).floor() as i64;
        if (self.mode & 1) != 0 && (((a + bb) % 5) + 5) % 5 == 0 {
            return TerrainHeight::new(TerrainHeight::INVALID);
        }
        if (self.mode & 2) != 0 && ((a % 7) + 7) % 7 == 0 {
            return TerrainHeight::new(-30500);
        }
        let h = (((a * 7 + bb * 13) % 4001) + 4001) % 4001 - 500;
        TerrainHeight::new(h as i16)
    }
}

#[allow(clippy::field_reassign_with_default)] // Ablauf wie C++
fn main() {
    let mut as_ = Airspaces::new();
    let mut slave = Airspaces::new();
    let mut pool: Pool = Vec::new();
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut w = io::BufWriter::new(stdout.lock());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let mut a = Args { it: line.split_whitespace() };
        let c = match a.it.next() {
            Some(c) => c.to_string(),
            None => continue,
        };
        let mut o: Vec<String> = Vec::new();
        match c.as_str() {
            "reset" => {
                as_ = Airspaces::new();
                slave = Airspaces::new();
                pool.clear();
                o.push("ok".into());
            }
            "circle" => {
                let id = a.i();
                let loc = a.gp();
                let r = a.n();
                common(&mut a, AbstractAirspace::new_circle(loc, r), id, &mut as_, &mut pool);
                o.push("ok".into());
            }
            "poly" => {
                let id = a.i();
                let convex = a.i();
                let n = a.i();
                let mut pts = Vec::new();
                for _ in 0..n {
                    pts.push(a.gp());
                }
                let mut p = AbstractAirspace::new_polygon(&pts);
                if convex != 0 {
                    p.make_convex();
                }
                common(&mut a, p, id, &mut as_, &mut pool);
                o.push("ok".into());
            }
            "optimise" => {
                let s0 = *as_.get_serial();
                as_.optimise();
                o.push("size".into());
                o.push(as_.get_size().to_string());
                o.push("empty".into());
                b(&mut o, as_.is_empty());
                o.push("serial".into());
                b(&mut o, s0 != *as_.get_serial());
                o.push("ids".into());
                ids(&mut o, &pool, &as_.query_all());
            }
            "qall" => ids(&mut o, &pool, &as_.query_all()),
            "qrange" => {
                let l = a.gp();
                let r = a.n();
                ids(&mut o, &pool, &as_.query_within_range(&l, r));
            }
            "qinside" => {
                let l = a.gp();
                ids(&mut o, &pool, &as_.query_inside(&l));
            }
            "qinsideac" => {
                let s = a.st();
                ids(&mut o, &pool, &as_.query_inside_aircraft(&s));
            }
            "qint" => {
                let a1 = a.gp();
                let b1 = a.gp();
                ids(&mut o, &pool, &as_.query_intersecting(&a1, &b1));
            }
            "vint" => {
                let a1 = a.gp();
                let b1 = a.gp();
                let inc = a.i();
                let state = a.st();
                let perf = a.perf();
                let mut v = RecVisitor {
                    base: IntersectionVisitorBase::default(),
                    state,
                    perf,
                    pool: pool.clone(),
                    out: Vec::new(),
                    n: 0,
                };
                as_.visit_intersecting(&a1, &b1, inc != 0, &mut v);
                o.push(v.n.to_string());
                o.extend(v.out);
            }
            "inside" => {
                let id = a.i();
                let l = a.gp();
                b(&mut o, get(&pool, id).borrow().inside_geo(&l));
            }
            "insideac" => {
                let id = a.i();
                let s = a.st();
                b(&mut o, get(&pool, id).borrow().inside_aircraft(&s));
            }
            "isect" => {
                let id = a.i();
                let a1 = a.gp();
                let b1 = a.gp();
                let v = get(&pool, id).borrow().intersects(&a1, &b1, as_.get_projection());
                ovec(&mut o, &v);
            }
            "closest" => {
                let id = a.i();
                let l = a.gp();
                let p = get(&pool, id).borrow().closest_point(&l, as_.get_projection());
                og(&mut o, &p);
            }
            "icept" => {
                let id = a.i();
                let s = a.st();
                let p = a.perf();
                let a1 = a.gp();
                let b1 = a.gp();
                let r = get(&pool, id).borrow().intercept(&s, &p, &a1, &b1);
                osol(&mut o, &r);
            }
            "iceptto" => {
                let id = a.i();
                let s = a.st();
                let e = a.gp();
                let p = a.perf();
                let r = get(&pool, id).borrow().intercept_to(&s, &e, as_.get_projection(), &p);
                osol(&mut o, &r);
            }
            "clr" => {
                let id = a.i();
                let ptr = get(&pool, id);
                let mut g = ptr.borrow_mut();
                let v = g.get_clearance(as_.get_projection()).clone();
                o.push(v.len().to_string());
                for i in v.iter() {
                    og(&mut o, &i.location);
                    o.push(i.flat_location.x.to_string());
                    o.push(i.flat_location.y.to_string());
                }
                o.push(conv(&g));
            }
            "clrclr" => {
                let id = a.i();
                get(&pool, id).borrow_mut().clear_clearance();
                o.push("ok".into());
            }
            "bbox" => {
                let id = a.i();
                let bb = get(&pool, id).borrow_mut().get_bounding_box(as_.get_projection());
                o.push(bb.lower_left.x.to_string());
                o.push(bb.lower_left.y.to_string());
                o.push(bb.upper_right.x.to_string());
                o.push(bb.upper_right.y.to_string());
            }
            "setgl" => {
                let id = a.i();
                let v = a.n();
                get(&pool, id).borrow_mut().set_ground_level(v);
                o.push("ok".into());
            }
            "setfl" => {
                let id = a.i();
                let v = a.n();
                get(&pool, id).borrow_mut().set_flight_level(AtmosphericPressure::hecto_pascal(v));
                o.push("ok".into());
            }
            "setact" => {
                let id = a.i();
                let m = act(a.i());
                get(&pool, id).borrow_mut().set_activity(m);
                o.push("ok".into());
            }
            "info" => {
                let id = a.i();
                let ptr = get(&pool, id);
                let p = ptr.borrow();
                o.push(
                    match p.get_shape() {
                        Shape::Circle { .. } => "0",
                        Shape::Polygon => "1",
                    }
                    .into(),
                );
                o.push((p.get_class() as u8).to_string());
                o.push((p.get_type() as u8).to_string());
                o.push((p.get_type_or_class() as u8).to_string());
                o.push((p.get_class_or_type() as u8).to_string());
                b(&mut o, p.is_base_terrain());
                b(&mut o, p.need_ground_level());
                b(&mut o, p.is_active());
                for al in [p.get_base(), p.get_top()] {
                    o.push((al.reference as u8).to_string());
                    o.push(hx(al.altitude));
                    o.push(hx(al.flight_level));
                    o.push(hx(al.altitude_above_terrain));
                }
                o.push(p.get_name().to_string());
                o.push(conv(&p));
                o.push(p.get_points().len().to_string());
                og(&mut o, &p.get_reference_location());
                og(&mut o, &p.get_center());
                let gb = p.get_geo_bounds();
                o.push(hx(gb.get_west().native_value()));
                o.push(hx(gb.get_east().native_value()));
                o.push(hx(gb.get_south().native_value()));
                o.push(hx(gb.get_north().native_value()));
                b(&mut o, p.get_radio_frequency().is_defined());
            }
            "alt" => {
                let id = a.i();
                let s = a.st();
                let margin = a.n();
                let ptr = get(&pool, id);
                let p = ptr.borrow();
                let st = altitude_state(&s);
                o.push(hx(p.get_base_altitude(&st)));
                o.push(hx(p.get_top_altitude(&st)));
                b(&mut o, p.get_base().is_above(&st, margin));
                b(&mut o, p.get_base().is_below(&st, margin));
                b(&mut o, p.get_top().is_above(&st, margin));
                b(&mut o, p.get_top().is_below(&st, margin));
                b(&mut o, p.inside_altitude(&st));
            }
            "prefix" => {
                let id = a.i();
                let pre = a.s();
                b(&mut o, get(&pool, id).borrow().match_name_prefix(&pre));
            }
            "amisc" => {
                let op = a.s();
                match op.as_str() {
                    "rfset" => {
                        let id = a.i();
                        let khz = a.i() as u32;
                        let p = get(&pool, id);
                        p.borrow_mut().set_radio_frequency(RadioFrequency::from_kilo_hertz(khz));
                        let g = p.borrow().get_radio_frequency();
                        b(&mut o, g.is_defined());
                        if g.is_defined() { o.push(g.get_kilo_hertz().to_string()); }
                    }
                    "wcdef" => {
                        let mut cfg = AirspaceWarningConfig::default();
                        cfg.set_defaults();
                        o.push(cfg.warning_time.to_string());
                        b(&mut o, cfg.repetitive_sound);
                        o.push(cfg.acknowledgement_time.to_string());
                        o.push(cfg.altitude_warning_margin.to_string());
                        for c in cfg.class_warnings.iter() { b(&mut o, *c); }
                    }
                    "isinv" => {
                        let mut sol = AirspaceInterceptSolution::invalid();
                        sol.distance = a.n(); sol.elapsed_time = a.n(); sol.altitude = a.n();
                        b(&mut o, sol.is_valid());
                        sol.set_invalid();
                        b(&mut o, sol.is_valid());
                        o.push(hx(sol.distance));
                        o.push(hx(sol.elapsed_time));
                    }
                    "clrall" => {
                        as_.clear(); pool.clear(); slave = Airspaces::new();
                        o.push("ok".into());
                    }
                    "shigh" => {
                        let x = a.alt(); let y = a.alt();
                        b(&mut o, AirspaceAltitude::sort_highest(&x, &y));
                        b(&mut o, AirspaceAltitude::sort_highest(&y, &x));
                    }
                    "th" => {
                        let th = engine_airspace::airspaces_terrain::TerrainHeight::new(a.i() as i16);
                        b(&mut o, th.is_invalid());
                        b(&mut o, th.is_water());
                        o.push(th.get_value().to_string());
                    }
                    _ => {}
                }
            }
            "actm" => {
                let x = act(a.i());
                let y = act(a.i());
                b(&mut o, x.matches(y));
                b(&mut o, x.equals(y));
            }
            "rf" => {
                let khz = a.i() as u32;
                let off = a.i();
                let mut f = RadioFrequency::from_kilo_hertz(khz);
                b(&mut o, f.is_defined());
                if f.is_defined() {
                    o.push(f.get_kilo_hertz().to_string());
                    f.offset_kilo_hertz(off);
                    b(&mut o, f.is_defined());
                    if f.is_defined() {
                        o.push(f.get_kilo_hertz().to_string());
                    }
                }
                let m = a.i() as u32;
                let k = a.i() as u32;
                let g = RadioFrequency::from_mega_kilo_hertz(m, k);
                b(&mut o, g.is_defined());
                if g.is_defined() {
                    o.push(g.get_kilo_hertz().to_string());
                }
                let h = RadioFrequency::convert(a.n());
                b(&mut o, h.is_defined());
                if h.is_defined() {
                    o.push(h.get_kilo_hertz().to_string());
                }
            }
            "setfls" => {
                let v = a.n();
                as_.set_flight_levels(AtmosphericPressure::hecto_pascal(v));
                o.push("ok".into());
            }
            "setacts" => {
                let m = act(a.i());
                as_.set_activity(m);
                o.push("ok".into());
            }
            "clrclrs" => {
                as_.clear_clearances();
                o.push("ok".into());
            }
            "sync" => {
                let l = a.gp();
                let r = a.n();
                let pr = pred(&mut a);
                let s0 = *slave.get_serial();
                let ch = slave.synchronise_in_range(&as_, &l, r, &*pr);
                b(&mut o, ch);
                b(&mut o, s0 != *slave.get_serial());
                ids(&mut o, &pool, &slave.query_all());
            }
            "filter" => {
                let l = a.gp();
                let cls = a.i();
                let pre = a.s();
                let dir = a.n();
                let dist = a.n();
                let f = AirspaceFilterData {
                    cls: AirspaceClass::from_u8(cls as u8).unwrap(),
                    name_prefix: if pre == "-" { None } else { Some(pre.as_str()) },
                    direction: Angle::native(dir),
                    distance: dist,
                };
                let v = filter_airspaces(&as_, &l, &f);
                o.push(v.len().to_string());
                for i in &v {
                    let gv = i.get_vector(&l, as_.get_projection());
                    o.push(id_of(&pool, i.get_airspace()).to_string());
                    o.push(hx(gv.distance));
                    o.push(hx(gv.bearing.native_value()));
                }
            }
            "soonest" => {
                let s = a.st();
                let p = a.perf();
                let mt = a.n();
                let pr = pred(&mut a);
                let r = find_soonest_airspace(&as_, &s, &p, &*pr, mt);
                o.push(match r {
                    Some(x) => id_of(&pool, &x).to_string(),
                    None => "-1".into(),
                });
            }
            "predchk" => {
                let id = a.i();
                let pr = pred(&mut a);
                b(&mut o, pr(&get(&pool, id).borrow()));
            }
            "isort" => {
                let id = a.i();
                let start = a.gp();
                let n = a.i();
                let ptr = get(&pool, id);
                let g = ptr.borrow();
                let mut sorter = AirspaceIntersectSort::new(start, &g);
                for _ in 0..n {
                    let t = a.n();
                    let p = a.gp();
                    sorter.add(t, p);
                }
                b(&mut o, sorter.is_empty());
                let top = sorter.top();
                b(&mut o, top.is_some());
                if let Some(t) = top {
                    og(&mut o, &t);
                }
                let all = sorter.all();
                ovec(&mut o, &all);
            }
            "pgen" => {
                let p = a.perf();
                let d = a.n();
                let dh = a.n();
                o.push(hx(p.solution_general(d, dh)));
            }
            "pvert" => {
                let p = a.perf();
                let d = a.n();
                let alt = a.n();
                let base = a.n();
                let top = a.n();
                let mut ia = 0.0;
                let r = p.solution_vertical(d, alt, base, top, &mut ia);
                o.push(hx(r));
                if r >= 0.0 {
                    o.push(hx(ia));
                }
            }
            "phor" => {
                let p = a.perf();
                let dmin = a.n();
                let dmax = a.n();
                let alt = a.n();
                let h = a.n();
                let mut id = 0.0;
                let r = p.solution_horizontal(dmin, dmax, alt, h, &mut id);
                o.push(hx(r));
                if r >= 0.0 {
                    o.push(hx(id));
                }
            }
            "warn" => {
                let cfg = a.wcfg();
                let mut pol = a.wpolar();
                let ptg = a.n();
                let ptf = a.n();
                let s0st = a.fs();
                let nops = a.i();
                let no_ts = TaskStats::default();
                let mut m = AirspaceWarningManager::new(&cfg, &as_);
                m.set_prediction_time_glide(ptg);
                m.set_prediction_time_filter(ptf);
                m.reset(&s0st);
                for _ in 0..nops {
                    let op = a.s();
                    let sb = m.get_serial();
                    let mut changed = false;
                    o.push("|".into());
                    o.push(op.clone());
                    match op.as_str() {
                        "u" => {
                            let st = a.fs();
                            let circ = a.i() != 0;
                            let dt = a.u();
                            let hasts = a.i();
                            if hasts != 0 {
                                let mut ts = TaskStats::default();
                                ts.task_valid = a.i() != 0;
                                ts.current_leg.location_remaining = a.gp();
                                ts.current_leg.solution_remaining = a.wgr();
                                changed = m.update(&st, &pol, &ts, circ, dt);
                            } else {
                                changed = m.update(&st, &pol, &no_ts, circ, dt);
                            }
                        }
                        "ack" => {
                            let id = a.i();
                            m.acknowledge(&get(&pool, id));
                        }
                        "ackw" => {
                            let id = a.i();
                            let set = a.i() != 0;
                            m.acknowledge_warning(&get(&pool, id), set);
                        }
                        "acki" => {
                            let id = a.i();
                            let set = a.i() != 0;
                            m.acknowledge_inside(&get(&pool, id), set);
                        }
                        "ackd" => {
                            let id = a.i();
                            let set = a.i() != 0;
                            m.acknowledge_day(&get(&pool, id), set);
                        }
                        "acka" => m.acknowledge_all(),
                        "clear" => m.clear(),
                        "cfg" => {
                            let c2 = a.wcfg();
                            m.set_config(&c2);
                        }
                        "ptg" => {
                            let x = a.n();
                            m.set_prediction_time_glide(x);
                        }
                        "ptf" => {
                            let x = a.n();
                            m.set_prediction_time_filter(x);
                        }
                        "rst" => {
                            let st = a.fs();
                            m.reset(&st);
                        }
                        "pol" => pol = a.wpolar(),
                        "gcfg" => pcfg(&mut o, m.get_config()),
                        "gproj" => {
                            let gl = a.gp();
                            let fp = m.get_projection().project_integer(&gl);
                            o.push(fp.x.to_string());
                            o.push(fp.y.to_string());
                        }
                        "gnew" => {
                            let ap = get(&pool, a.i());
                            let _ = m.get_new_warning_ptr(&ap);
                            o.push("1".into());
                        }
                        _ => {}
                    }
                    wl(&mut o, &m, changed, sb, &pool);
                }
            }
            "perf" => {
                let kind = a.i();
                let mut p = AirspaceAircraftPerformance::simple();
                if kind == 0 {
                    let pol = a.wpolar();
                    p = AirspaceAircraftPerformance::from_polar(&pol);
                } else if kind == 1 {
                    let cutoff = a.n();
                    let n = a.i();
                    let mut f = AircraftStateFilter::with_cutoff_wavelength(cutoff);
                    for k in 0..n {
                        let st = a.fs();
                        if k == 0 {
                            f.reset(&st);
                        } else {
                            f.update(&st);
                        }
                    }
                    p = AirspaceAircraftPerformance::from_filter(&f);
                } else if kind == 2 {
                    let pol = a.wpolar();
                    let gr = a.wgr();
                    p = AirspaceAircraftPerformance::from_polar_solution(&pol, &gr);
                }
                perfout(&mut o, &p);
                let nq = a.i();
                for _ in 0..nq {
                    let d = a.n();
                    let dh = a.n();
                    let alt = a.n();
                    let base = a.n();
                    let top = a.n();
                    let dmin = a.n();
                    let dmax = a.n();
                    let h = a.n();
                    o.push(hx(p.solution_general(d, dh)));
                    let mut ia = 0.0;
                    let rv = p.solution_vertical(d, alt, base, top, &mut ia);
                    o.push(hx(rv));
                    o.push(hx(ia));
                    let mut id = 0.0;
                    let rh = p.solution_horizontal(dmin, dmax, alt, h, &mut id);
                    o.push(hx(rh));
                    o.push(hx(id));
                }
            }
            "setgls" => {
                let mode = a.i();
                as_.set_ground_levels(&SynthTerrain { mode });
                let mut ord: Vec<&(i32, AirspacePtr)> = pool.iter().collect();
                ord.sort_by_key(|x| x.0);
                for kv in ord {
                    let ab = kv.1.borrow();
                    o.push(hx(ab.get_base().altitude));
                    o.push(hx(ab.get_top().altitude));
                    b(&mut o, ab.get_base().need_ground_level());
                    b(&mut o, ab.get_top().need_ground_level());
                }
            }
            "vemp" => {
                let id = a.i();
                let vs = a.st();
                let vp = a.perf();
                let base = IntersectionVisitorBase::default();
                let sl = base.intercept(&get(&pool, id).borrow(), &vs, &vp);
                b(&mut o, sl.is_valid());
            }
            "aclr" => {
                as_.clear();
                o.push(as_.get_size().to_string());
                b(&mut o, as_.is_empty());
            }
            "mterr" => {
                let h = TerrainHeight::new(a.i() as i16);
                b(&mut o, h.is_invalid());
                b(&mut o, h.is_water());
                o.push(h.get_value().to_string());
            }
            "mser" => {
                let n = a.i();
                let mut sr = Serial::default();
                let z = Serial::default();
                for _ in 0..n {
                    sr.increment();
                }
                b(&mut o, sr == z);
                b(&mut o, sr != z);
            }
            "mact" => {
                let x = act(a.i());
                let d = AirspaceActivity::default();
                b(&mut o, d.equals(x));
                b(&mut o, d.matches(x));
            }
            "mrf" => {
                let mut f = RadioFrequency::from_kilo_hertz(a.i() as u32);
                b(&mut o, f.is_defined());
                if f.is_defined() {
                    o.push(f.get_kilo_hertz().to_string());
                }
                f.clear();
                b(&mut o, f.is_defined());
            }
            "mwcfg" => {
                let mut wc = AirspaceWarningConfig::default();
                wc.set_defaults();
                pcfg(&mut o, &wc);
            }
            "msol" => {
                let mut sol = AirspaceInterceptSolution::invalid();
                sol.location = a.gp();
                sol.distance = a.n();
                sol.altitude = a.n();
                sol.elapsed_time = a.n();
                b(&mut o, sol.is_valid());
                o.push(hx(sol.distance));
                o.push(hx(sol.elapsed_time));
                sol.set_invalid();
                b(&mut o, sol.is_valid());
                o.push(hx(sol.distance));
                o.push(hx(sol.elapsed_time));
                og(&mut o, &sol.location);
            }
            "msort" => {
                let x = a.alt();
                let y = a.alt();
                b(&mut o, AirspaceAltitude::sort_highest(&x, &y));
                b(&mut o, AirspaceAltitude::sort_highest(&y, &x));
                b(&mut o, AirspaceAltitude::sort_highest(&x, &x));
            }
            "mfd" => {
                let fd = AirspaceFilterData::default();
                o.push((fd.cls as i32).to_string());
                b(&mut o, fd.name_prefix.is_none());
                o.push(hx(fd.direction.native_value()));
                o.push(hx(fd.distance));
            }
            "msel" => {
                let id = a.i();
                let l = a.gp();
                let mut si = AirspaceSelectInfo::new(get(&pool, id));
                let v1 = si.get_vector(&l, as_.get_projection());
                o.push(hx(v1.distance));
                o.push(hx(v1.bearing.native_value()));
                si.reset_vector();
                let v2 = si.get_vector(&l, as_.get_projection());
                o.push(hx(v2.distance));
                o.push(hx(v2.bearing.native_value()));
                o.push(id_of(&pool, si.get_airspace()).to_string());
            }
            "msrf" => {
                let id = a.i();
                let khz = a.i() as u32;
                let ptr = get(&pool, id);
                ptr.borrow_mut().set_radio_frequency(RadioFrequency::from_kilo_hertz(khz));
                let rf = ptr.borrow().get_radio_frequency();
                b(&mut o, rf.is_defined());
                if rf.is_defined() {
                    o.push(rf.get_kilo_hertz().to_string());
                }
            }
            _ => o.push("unbekannt".into()),
        }
        writeln!(w, "{} {}", c, o.join(" ")).unwrap();
    }
}
