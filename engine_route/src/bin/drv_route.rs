// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber des Differenztests (Gegenstück: vergleich/drv_route.cpp). Eingabe/Ausgabe: je Zeile ein Befehl, f64 als Hex-Bits.
use engine_airspace::abstract_airspace::AbstractAirspace;
use engine_airspace::altitude::AirspaceAltitude;
use engine_airspace::class::AirspaceClass;
use engine_airspace::{AirspaceActivity, Airspaces};
use engine_glide::{GlidePolar, GlideSettings};
use engine_route::config::{ReachMode, RouteMode, RoutePlannerConfig};
use engine_route::config::ConfigPolar;
use engine_route::flat_triangle_fan::FlatTriangleFanVisitor;
use engine_route::reach_result::Validity;
use engine_route::route_link::{RouteLink, RoutePoint};
use engine_route::route_planner::{Route, RoutePlanner};
use engine_route::route_polar::{RoutePolar, ROUTEPOLAR_POINTS};
use engine_route::route_polars::RoutePolars;
use engine_route::terrain::{RouteTerrain, SyntheticRasterMap};
use engine_route::terrain_route::TerrainRoute;
use engine_route::airspace_route::AirspaceRoute;
use geo_core::flat::{AFlatGeoPoint, FlatGeoPoint, FlatProjection};
use geo_core::{AGeoPoint, AltitudeReference, GeoBounds, GeoPoint, SpeedVector};
use math_core::Angle;
use std::cell::RefCell;
use std::io::{self, BufRead, Write};
use std::rc::Rc;

pub fn hx(x: f64) -> String {
    format!("{:016x}", x.to_bits())
}
fn hex_to_double(s: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(s, 16).unwrap())
}

pub struct Args<'a> {
    it: std::str::SplitWhitespace<'a>,
}
impl<'a> Args<'a> {
    pub fn n(&mut self) -> f64 {
        hex_to_double(self.it.next().unwrap())
    }
    pub fn i(&mut self) -> i32 {
        self.it.next().unwrap().parse().unwrap()
    }
    pub fn s(&mut self) -> String {
        self.it.next().unwrap().to_string()
    }
    pub fn gp(&mut self) -> GeoPoint {
        let lon = self.n();
        let lat = self.n();
        GeoPoint::new(Angle::native(lon), Angle::native(lat))
    }
}

pub struct Out(pub String);
impl Out {
    pub fn d(&mut self, x: f64) {
        self.0.push_str(&hx(x));
    }
    pub fn sp(&mut self) {
        self.0.push(' ');
    }
    pub fn pi(&mut self, v: i64) {
        self.0.push_str(&v.to_string());
    }
    pub fn b(&mut self, v: bool) {
        self.0.push(if v { '1' } else { '0' });
    }
    pub fn og(&mut self, p: &GeoPoint) {
        self.d(p.longitude.native_value());
        self.sp();
        self.d(p.latitude.native_value());
    }
    pub fn ogv(&mut self, p: &GeoPoint) {
        self.b(p.is_valid());
        if p.is_valid() {
            self.sp();
            self.og(p);
        }
    }
    pub fn or(&mut self, p: &RoutePoint) {
        self.pi(p.point.x as i64);
        self.sp();
        self.pi(p.point.y as i64);
        self.sp();
        self.pi(p.altitude as i64);
    }
    pub fn ol(&mut self, l: &RouteLink) {
        self.or(&l.first());
        self.sp();
        self.or(&l.second());
        self.sp();
        self.d(l.d);
        self.sp();
        self.d(l.inv_d);
        self.sp();
        self.pi(l.polar_index as i64);
    }
    pub fn osol(&mut self, r: &Route) {
        self.pi(r.len() as i64);
        for p in r {
            self.sp();
            self.og(&p.point);
            self.sp();
            self.d(p.altitude);
        }
    }
}

pub struct Ctx {
    pub gs: GlideSettings,
    pub polar: GlidePolar,
    pub safety: GlidePolar,
    pub wind: SpeedVector,
    pub cfg: RoutePlannerConfig,
}

pub fn read_ctx(a: &mut Args) -> Ctx {
    let mut gs = GlideSettings::new();
    gs.set_defaults();
    gs.predict_wind_drift = a.i() != 0;
    let mc = a.n();
    let bugs = a.n();
    let ballast = a.n();
    let smc = a.n();
    let mut polar = GlidePolar::new(0.0, bugs, ballast);
    polar.set_mc(mc);
    let mut safety = GlidePolar::new(0.0, bugs, ballast);
    safety.set_mc(smc);
    let wb = a.n();
    let wn = a.n();
    let wind = SpeedVector { bearing: Angle::native(wb), norm: wn };
    let mut cfg = RoutePlannerConfig::default();
    cfg.set_defaults();
    cfg.mode = match a.i() {
        0 => RouteMode::NONE,
        1 => RouteMode::TERRAIN,
        2 => RouteMode::AIRSPACE,
        _ => RouteMode::BOTH,
    };
    cfg.allow_climb = a.i() != 0;
    cfg.use_ceiling = a.i() != 0;
    cfg.safety_height_terrain = a.n();
    cfg.reach_calc_mode = match a.i() {
        0 => ReachMode::OFF,
        1 => ReachMode::STRAIGHT,
        _ => ReachMode::TURNING,
    };
    cfg.reach_polar_mode = match a.i() {
        0 => ConfigPolar::TASK,
        _ => ConfigPolar::SAFETY,
    };
    Ctx { gs, polar, safety, wind, cfg }
}

fn alt(a: &mut Args) -> AirspaceAltitude {
    let r = a.i();
    let reference = match r {
        0 => AltitudeReference::AGL,
        1 => AltitudeReference::MSL,
        _ => AltitudeReference::STD,
    };
    AirspaceAltitude { reference, altitude: a.n(), flight_level: a.n(), altitude_above_terrain: a.n() }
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
fn acommon(a: &mut Args, mut p: AbstractAirspace, master: &mut Airspaces) {
    let name = a.s();
    let cls = a.i();
    let typ = a.i();
    let base = alt(a);
    let top = alt(a);
    let days = a.i();
    p.set_properties(
        name,
        AirspaceClass::from_u8(cls as u8).unwrap(),
        AirspaceClass::from_u8(typ as u8).unwrap(),
        base,
        top,
    );
    p.set_days(act(days));
    master.add(Rc::new(RefCell::new(p)));
}

struct FanPrinter {
    o: String,
}
impl FlatTriangleFanVisitor for FanPrinter {
    fn visit_fan(&mut self, origin: FlatGeoPoint, fan: &[FlatGeoPoint]) {
        self.o.push_str(&format!("fan {} {} {}", origin.x, origin.y, fan.len()));
        for p in fan {
            self.o.push_str(&format!(" {} {}", p.x, p.y));
        }
        self.o.push(' ');
    }
}

fn main() {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut w = io::BufWriter::new(stdout.lock());
    let mut tmap: Option<Rc<SyntheticRasterMap>> = None;
    let mut master = Airspaces::new();
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let mut it = line.split_whitespace();
        let c = match it.next() {
            Some(c) => c.to_string(),
            None => continue,
        };
        let mut a = Args { it };
        let mut o = Out(String::new());
        o.0.push_str(&c);
        o.0.push(' ');
        let terr_dyn = |t: &Option<Rc<SyntheticRasterMap>>| -> Option<Rc<dyn RouteTerrain>> {
            t.as_ref().map(|r| r.clone() as Rc<dyn RouteTerrain>)
        };
        match c.as_str() {
            "tmap" => {
                let first = a.s();
                if first == "none" {
                    tmap = None;
                } else {
                    let sx: u32 = first.parse().unwrap();
                    let sy = a.i() as u32;
                    let tsx = a.i() as u32;
                    let tsy = a.i() as u32;
                    let mask = a.i() as u32;
                    let mode = a.i() as u32;
                    let (l0, l1, l2, l3) = (a.n(), a.n(), a.n(), a.n());
                    tmap = Some(Rc::new(SyntheticRasterMap::new((sx, sy), (tsx, tsy), mask, mode, l0, l1, l2, l3)));
                }
                o.0.push_str("ok");
            }
            "th" => {
                let p = a.gp();
                match &tmap {
                    None => o.0.push_str("none"),
                    Some(m) => o.pi(m.get_height(&p).get_value() as i64),
                }
            }
            "tfi" => {
                let org = a.gp();
                let ho = a.i();
                let d = a.gp();
                let hd = a.i();
                let (virt, ceil, safety) = (a.i(), a.i(), a.i());
                match &tmap {
                    None => o.0.push_str("none"),
                    Some(m) => {
                        let r = m.first_intersection(&org, ho, &d, hd, virt, ceil, safety);
                        o.b(r.is_valid());
                        if r.is_valid() {
                            o.sp();
                            o.og(&r.location);
                            o.sp();
                            o.pi(r.height as i64);
                        }
                    }
                }
            }
            "tgi" => {
                let org = a.gp();
                let ho = a.i();
                let hg = a.i();
                let d = a.gp();
                let fl = a.i();
                match &tmap {
                    None => o.0.push_str("none"),
                    Some(m) => {
                        let r = m.ground_intersection(&org, ho, hg, &d, fl);
                        o.ogv(&r);
                    }
                }
            }
            "rres" => {
                use engine_route::reach_result::ReachResult;
                let mut r = ReachResult::new();
                r.direct = a.i();
                r.terrain = a.i();
                r.terrain_valid = match a.i() {
                    0 => Validity::INVALID,
                    1 => Validity::VALID,
                    _ => Validity::UNREACHABLE,
                };
                let dl = a.i();
                o.b(r.is_reachable_direct());
                o.sp();
                o.b(r.is_reachable_terrain());
                o.sp();
                o.b(r.is_reach_relevant());
                o.sp();
                if r.terrain_valid != Validity::VALID || (r.direct - r.terrain).abs() < 10 || r.direct != 0 {
                    o.b(r.is_delta_considerable());
                } else {
                    o.0.push('x');
                }
                o.sp();
                let mut r2 = r;
                r2.add(dl);
                o.pi(r2.direct as i64);
                o.sp();
                o.pi(r2.terrain as i64);
                o.sp();
                r2 = r;
                r2.subtract(dl);
                o.pi(r2.direct as i64);
                o.sp();
                o.pi(r2.terrain as i64);
                o.sp();
                r2 = r;
                r2.clear();
                o.pi(r2.terrain_valid as i64);
            }
            "tnear" => {
                // w30: DIREKTER Aufruf von add_nearby_terrain mit vorgegebener Projektion (nicht ueber Solve erreichbar),
                // damit der Zweig "nicht kurze Kante, aber d <= 0 bzw. NaN" gegen C++ laeuft.
                let mut x = read_ctx(&mut a);
                // ohne Steigflug und mit p weit unter e1 ist die Kante e1->p nicht erreichbar: Rueckkehr vor link_cleared
                // (dort braeuchte der A*-Baum den Knoten e1; C++ stuerzt sonst ab). Die Sweeps laufen vorher.
                x.cfg.allow_climb = false;
                let centre = a.gp();
                let (cos, r_cos, scale) = (a.n(), a.n(), a.n());
                let mut v = [0i32; 12];
                for e in v.iter_mut() {
                    *e = a.i();
                }
                let pt = |k: usize| RoutePoint::new(v[3 * k], v[3 * k + 1], v[3 * k + 2]);
                let (e1, e2, p, goal) = (pt(0), pt(1), pt(2), pt(3));
                let mut tr = RoutePlanner::<TerrainRoute>::new_terrain();
                tr.reset();
                tr.update_polar_terrain(&x.gs, &x.cfg, &x.polar, &x.safety, &x.wind, 0);
                tr.core.rpolars_route.set_config(&x.cfg, 100_000_000, 100_000_000);
                tr.core.projection = FlatProjection { center: centre, cos, r_cos, approx_scale: scale };
                tr.core.astar_goal = goal;
                let e = RouteLink::new(e1, e2, &tr.core.projection);
                engine_route::terrain_route::add_nearby_terrain(&mut tr.d, &mut tr.core, &p, &e);
                let cl = RouteLink::new(e1, p, &tr.core.projection);
                o.b(cl.base.is_short());
                o.sp();
                o.b(cl.d > 0.0);
                o.sp();
                o.b(tr.core.is_set_unique(&cl.base));
                for sign in [1, -1] {
                    let ld = tr.core.rpolars_route.neighbour_link(&e1, &p, &tr.core.projection, sign);
                    o.sp();
                    o.or(&ld.second());
                    o.sp();
                    o.b(tr.core.is_set_unique(&ld.base));
                }
            }
            "rmisc" => {
                use engine_route::astar::AStar;
                use engine_route::route_planner::StaticRoute;
                let n = a.i();
                let mut src: Route = Vec::new();
                for _ in 0..n {
                    let g = a.gp();
                    let al = a.i();
                    src.push(AGeoPoint::new(g, al as f64));
                }
                let mut sr = StaticRoute::new();
                sr.clear();
                sr.assign(&src);
                o.pi(sr.len() as i64);
                o.sp();
                o.b(sr.full());
                o.sp();
                o.b(sr.is_empty());
                for q in sr.as_slice() {
                    o.sp();
                    o.og(&q.point);
                    o.sp();
                    o.pi(q.altitude as i64);
                }
                o.sp();
                let (x1, y1, a1, x2, y2, a2) = (a.i(), a.i(), a.i(), a.i(), a.i(), a.i());
                let proj = FlatProjection::new(GeoPoint::new(Angle::degrees(8.0), Angle::degrees(47.0)));
                let l = RouteLink::new(RoutePoint::new(x1, y1, a1), RoutePoint::new(x2, y2, a2), &proj);
                o.pi(l.base.distance() as i64);
                o.sp();
                let n1 = RoutePoint::new(x1, y1, a1);
                let n2 = RoutePoint::new(x2, y2, a2);
                let mut ast = AStar::<RoutePoint>::with_node(n1);
                o.pi(ast.get_node_count() as i64);
                o.sp();
                ast.restart(n2);
                o.pi(ast.get_node_count() as i64);
                o.sp();
                {
                    use engine_route::flat_triangle_fan::FlatTriangleFan;
                    use engine_route::reach_result::ReachResult;
                    let ad = AStar::<RoutePoint>::default();
                    o.pi(ad.get_node_count() as i64);
                    o.sp();
                    let ft = FlatTriangleFan::new();
                    o.pi(ft.get_vertices().len() as i64);
                    o.sp();
                    let mut rr0 = ReachResult::default();
                    rr0.clear();
                    o.pi(rr0.terrain_valid as i64);
                    o.sp();
                    let ar0 = AirspaceRoute::default();
                    o.pi(ar0.airspace_size() as i64);
                    o.sp();
                    let _tr0 = TerrainRoute::default();
                    let _core0 = engine_route::route_planner::RoutePlannerCore::default();
                }
                match &tmap {
                    None => o.0.push_str("none"),
                    Some(m) => {
                        let gb = m.get_bounds();
                        o.d(gb.get_west().native_value());
                        o.sp();
                        o.d(gb.get_east().native_value());
                        o.sp();
                        o.d(gb.get_north().native_value());
                        o.sp();
                        o.d(gb.get_south().native_value());
                    }
                }
            }
            "rpolar" => {
                let mut gs = GlideSettings::new();
                gs.set_defaults();
                gs.predict_wind_drift = a.i() != 0;
                let mc = a.n();
                let bugs = a.n();
                let ballast = a.n();
                let mut p = GlidePolar::new(0.0, bugs, ballast);
                p.set_mc(mc);
                let wb = a.n();
                let wn = a.n();
                let glide = a.i() != 0;
                let wind = SpeedVector { bearing: Angle::native(wb), norm: wn };
                let mut rp = RoutePolar::default();
                rp.initialise(&gs, &p, &wind, glide);
                for i in 0..ROUTEPOLAR_POINTS as usize {
                    let pt = rp.get_point(i);
                    if pt.valid {
                        o.d(pt.slowness);
                        o.sp();
                        o.d(pt.gradient);
                        o.sp();
                        o.d(pt.inv_gradient);
                        o.sp();
                    }
                    o.b(pt.valid);
                    o.sp();
                }
                for i in 0..ROUTEPOLAR_POINTS as i32 {
                    let d = RoutePolar::index_to_dxdy(i);
                    o.0.push_str(&format!("{} {} ", d.x, d.y));
                }
            }
            "rpolarx" => {
                let mut gs = GlideSettings::new();
                gs.set_defaults();
                gs.predict_wind_drift = a.i() != 0;
                let mc = a.n();
                let bugs = a.n();
                let ballast = a.n();
                let (pa, pb, pc) = (a.n(), a.n(), a.n());
                let mut p = GlidePolar::new(0.0, bugs, ballast);
                p.set_coefficients(basis_core::polar::coefficients::PolarCoefficients::new(pa, pb, pc), true);
                p.set_mc(mc);
                let wb = a.n();
                let wn = a.n();
                let glide = a.i() != 0;
                let wind = SpeedVector { bearing: Angle::native(wb), norm: wn };
                let mut rp = RoutePolar::default();
                rp.initialise(&gs, &p, &wind, glide);
                for i in 0..ROUTEPOLAR_POINTS as usize {
                    let pt = rp.get_point(i);
                    if pt.valid {
                        o.d(pt.slowness);
                        o.sp();
                        o.d(pt.gradient);
                        o.sp();
                        o.d(pt.inv_gradient);
                        o.sp();
                    }
                    o.b(pt.valid);
                    o.sp();
                }
            }
            "rpolars" => {
                let x = read_ctx(&mut a);
                let hmin = a.i();
                let cruise = a.i();
                let ceiling = a.i();
                let centre = a.gp();
                let nq = a.i();
                let mut rp = RoutePolars::new();
                rp.set_config(&x.cfg, cruise, ceiling);
                rp.initialise(&x.gs, &x.polar, &x.wind, hmin);
                let proj = FlatProjection::new(centre);
                o.b(rp.can_climb());
                o.sp();
                o.pi(rp.get_floor() as i64);
                o.sp();
                o.pi(rp.get_safety_height() as i64);
                o.sp();
                o.pi(rp.cruise_altitude as i64);
                o.sp();
                o.pi(rp.climb_ceiling as i64);
                o.sp();
                o.b(rp.is_airspace_enabled());
                o.sp();
                o.b(rp.is_terrain_enabled());
                o.sp();
                o.b(rp.is_turning_reach_enabled());
                for q in 0..nq {
                    let (x1, y1, a1, x2, y2, a2) = (a.i(), a.i(), a.i(), a.i(), a.i(), a.i());
                    let p1 = RoutePoint::new(x1, y1, a1);
                    let p2 = RoutePoint::new(x2, y2, a2);
                    let l = RouteLink::new(p1, p2, &proj);
                    o.0.push_str(" | ");
                    o.ol(&l);
                    o.sp();
                    o.pi(rp.calc_time(&l) as i64);
                    o.sp();
                    o.d(rp.calc_v_height(&l));
                    o.sp();
                    o.b(rp.is_achievable(&l, false));
                    o.sp();
                    o.b(rp.is_achievable(&l, true));
                    o.sp();
                    o.pi(RoutePolars::round_time(rp.calc_time(&l)) as i64);
                    o.sp();
                    o.ol(&rp.generate_intermediate(&p1, &p2, &proj));
                    o.sp();
                    o.ol(&rp.neighbour_link(&p1, &p2, &proj, 1));
                    o.sp();
                    o.ol(&rp.neighbour_link(&p1, &p2, &proj, -1));
                    o.sp();
                    o.pi(rp.calc_glide_arrival(&AFlatGeoPoint::new(x1, y1, a1), FlatGeoPoint::new(x2, y2), &proj) as i64);
                    o.sp();
                    if let Some(m) = &tmap {
                        let cc = rp.check_clearance(&l, m.as_ref(), &proj);
                        o.b(cc.is_some());
                        o.sp();
                        if let Some(cc) = cc {
                            o.or(&cc);
                            o.sp();
                        }
                        let og = proj.unproject_integer(FlatGeoPoint::new(x1, y1));
                        let dg = proj.unproject_integer(FlatGeoPoint::new(x2, y2));
                        let ig = rp.intersection(&AGeoPoint::new(og, a1 as f64), &AGeoPoint::new(dg, a2 as f64), Some(m.as_ref()), &proj);
                        o.ogv(&ig);
                        o.sp();
                        let idx = (q * 7 + x1) & 31;
                        let ri = rp.reach_intercept(idx, &AFlatGeoPoint::new(x1, y1, a1), &og, Some(m.as_ref()), &proj);
                        o.pi(ri.x as i64);
                        o.sp();
                        o.pi(ri.y as i64);
                        o.sp();
                    }
                }
            }
            "rpolars2" => {
                let x = read_ctx(&mut a);
                let wb2 = a.n();
                let wn2 = a.n();
                let hmin = a.i();
                let centre = a.gp();
                let nq = a.i();
                let mut rp = RoutePolars::new();
                rp.set_config(&x.cfg, 0, 0);
                rp.initialise(&x.gs, &x.polar, &x.wind, hmin);
                rp.initialise(&x.gs, &x.polar, &SpeedVector { bearing: Angle::native(wb2), norm: wn2 }, hmin);
                let proj = FlatProjection::new(centre);
                for _ in 0..nq {
                    let (x1, y1, a1, x2, y2, a2) = (a.i(), a.i(), a.i(), a.i(), a.i(), a.i());
                    let p1 = RoutePoint::new(x1, y1, a1);
                    let p2 = RoutePoint::new(x2, y2, a2);
                    let l = RouteLink::new(p1, p2, &proj);
                    o.0.push_str(" | ");
                    o.ol(&l);
                    o.sp();
                    o.pi(rp.calc_time(&l) as i64);
                    o.sp();
                    o.b(rp.is_achievable(&l, false));
                    o.sp();
                    o.b(rp.is_achievable(&l, true));
                    o.sp();
                }
            }
            "reach" => {
                let x = read_ctx(&mut a);
                let hmin = a.i();
                let og = a.gp();
                let oalt = a.i();
                let hceil = a.i();
                let do_solve_raw = a.i();
                let do_solve = do_solve_raw != 0;
                let working = a.i() != 0;
                let nd = a.i();
                let mut tr = RoutePlanner::<TerrainRoute>::new_terrain();
                tr.reset();
                tr.set_terrain(terr_dyn(&tmap));
                tr.update_polar_terrain(&x.gs, &x.cfg, &x.polar, &x.safety, &x.wind, hmin);
                let fan = if do_solve_raw == 2 { engine_route::reach_fan::ReachFan::new() } else { tr.solve_reach(&AGeoPoint::new(og, oalt as f64), &x.cfg, hceil, do_solve, working) };
                o.b(fan.is_empty());
                o.sp();
                o.pi(fan.get_terrain_base() as i64);
                o.sp();
                o.d(fan.get_projection().get_approximate_scale());
                o.sp();
                for _ in 0..nd {
                    let dp = a.gp();
                    let da = a.i();
                    let r = fan.find_positive_arrival(&AGeoPoint::new(dp, da as f64), tr.d.get_reach_polar());
                    o.b(r.is_some());
                    if let Some(r) = r {
                        o.sp();
                        o.pi(r.direct as i64);
                        o.sp();
                        o.pi(r.terrain_valid as i64);
                        if r.terrain_valid != Validity::INVALID {
                            o.sp();
                            o.pi(r.terrain as i64);
                        }
                    }
                    o.sp();
                }
                let (b1, b2, b3, b4) = (a.n(), a.n(), a.n(), a.n());
                let bb = GeoBounds::from_nw_se(
                    GeoPoint::new(Angle::native(b1.min(b2)), Angle::native(b3.max(b4))),
                    GeoPoint::new(Angle::native(b1.max(b2)), Angle::native(b3.min(b4))),
                );
                let mut fp = FanPrinter { o: String::new() };
                fan.accept_in_range(&bb, &mut fp);
                o.0.push_str(&fp.o);
            }
            "areach" => {
                let x = read_ctx(&mut a);
                let hmin = a.i();
                let og = a.gp();
                let oalt = a.i();
                let hceil = a.i();
                let do_solve = a.i() != 0;
                let working = a.i() != 0;
                let mut ar = RoutePlanner::<AirspaceRoute>::new_airspace();
                ar.set_terrain(terr_dyn(&tmap));
                ar.update_polar_terrain(&x.gs, &x.cfg, &x.polar, &x.safety, &x.wind, hmin);
                let fan = ar.solve_reach(&AGeoPoint::new(og, oalt as f64), &x.cfg, hceil, do_solve, working);
                o.b(fan.is_empty());
                o.sp();
                o.pi(fan.get_terrain_base() as i64);
                o.sp();
                o.d(fan.get_projection().get_approximate_scale());
                o.sp();
                let (b1, b2, b3, b4) = (a.n(), a.n(), a.n(), a.n());
                let bb = GeoBounds::from_nw_se(
                    GeoPoint::new(Angle::native(b1.min(b2)), Angle::native(b3.max(b4))),
                    GeoPoint::new(Angle::native(b1.max(b2)), Angle::native(b3.min(b4))),
                );
                let mut fp = FanPrinter { o: String::new() };
                fan.accept_in_range(&bb, &mut fp);
                o.0.push_str(&fp.o);
            }
            "troute" | "aroute" => {
                let x = read_ctx(&mut a);
                let hmin = a.i();
                let og = a.gp();
                let oalt = a.i();
                let dg = a.gp();
                let dalt = a.i();
                let hceil = a.i();
                let condmode = a.i();
                let rep = a.i();
                let ao = AGeoPoint::new(og, oalt as f64);
                let ad = AGeoPoint::new(dg, dalt as f64);
                if c == "troute" {
                    let mut tr = RoutePlanner::<TerrainRoute>::new_terrain();
                    tr.reset();
                    tr.set_terrain(terr_dyn(&tmap));
                    tr.update_polar_terrain(&x.gs, &x.cfg, &x.polar, &x.safety, &x.wind, hmin);
                    let ok = tr.solve(&ao, &ad, &x.cfg, hceil);
                    o.b(ok);
                    o.sp();
                    o.osol(tr.get_solution());
                    o.sp();
                    o.ogv(&tr.intersection(&ao, &ad));
                    if rep > 0 {
                        if rep == 3 {
                            tr.update_polar(&x.gs, &x.cfg, &x.polar, &x.wind);
                        }
                        let ad2 = AGeoPoint::new(dg, if rep == 2 { (dalt + 37) as f64 } else { dalt as f64 });
                        o.sp();
                        let ok2 = tr.solve(&ao, &ad2, &x.cfg, hceil);
                        o.b(ok2);
                        o.sp();
                        o.osol(tr.get_solution());
                    }
                } else {
                    let mut ar = RoutePlanner::<AirspaceRoute>::new_airspace();
                    ar.set_terrain(terr_dyn(&tmap));
                    ar.update_polar_terrain(&x.gs, &x.cfg, &x.polar, &x.safety, &x.wind, hmin);
                    let cond = move |t: &AbstractAirspace| condmode == 0 || (t.get_type() as i32) % condmode != 0;
                    ar.synchronise(&master, &cond, &ao, &ad);
                    o.pi(ar.airspace_size() as i64);
                    o.sp();
                    let ok = ar.solve(&ao, &ad, &x.cfg, hceil);
                    o.b(ok);
                    o.sp();
                    o.osol(ar.get_solution());
                    o.sp();
                    o.ogv(&ar.intersection(&ao, &ad));
                    if rep > 0 {
                        if rep == 3 {
                            ar.update_polar(&x.gs, &x.cfg, &x.polar, &x.wind);
                        }
                        let ad2 = AGeoPoint::new(dg, if rep == 2 { (dalt + 37) as f64 } else { dalt as f64 });
                        o.sp();
                        let ok2 = ar.solve(&ao, &ad2, &x.cfg, hceil);
                        o.b(ok2);
                        o.sp();
                        o.osol(ar.get_solution());
                    }
                }
            }
            "troute2" | "aroute2" => {
                // mut5: Planer wiederverwenden wie im Betrieb (ProtectedRoutePlanner: SolveRoute = Synchronise + Solve, ResetFlight = Reset).
                // Solve A auf demselben Planer, dann modus 0: reset(); modus 1: kein Reset; danach Synchronise (nur Luftraum) + Solve B. Ausgabe: nur B.
                let x = read_ctx(&mut a);
                let hmin = a.i();
                let og = a.gp();
                let oalt = a.i();
                let dg = a.gp();
                let dalt = a.i();
                let hceil = a.i();
                let condmode = a.i();
                let modus = a.i();
                let og2 = a.gp();
                let oalt2 = a.i();
                let dg2 = a.gp();
                let dalt2 = a.i();
                let hceil2 = a.i();
                let ao = AGeoPoint::new(og, oalt as f64);
                let ad = AGeoPoint::new(dg, dalt as f64);
                let ao2 = AGeoPoint::new(og2, oalt2 as f64);
                let ad2 = AGeoPoint::new(dg2, dalt2 as f64);
                if c == "troute2" {
                    let mut tr = RoutePlanner::<TerrainRoute>::new_terrain();
                    tr.reset();
                    tr.set_terrain(terr_dyn(&tmap));
                    tr.update_polar_terrain(&x.gs, &x.cfg, &x.polar, &x.safety, &x.wind, hmin);
                    tr.solve(&ao, &ad, &x.cfg, hceil);
                    if modus == 0 {
                        tr.reset();
                    }
                    let ok = tr.solve(&ao2, &ad2, &x.cfg, hceil2);
                    o.b(ok);
                    o.sp();
                    o.osol(tr.get_solution());
                    o.sp();
                    o.ogv(&tr.intersection(&ao2, &ad2));
                } else {
                    let mut ar = RoutePlanner::<AirspaceRoute>::new_airspace();
                    ar.set_terrain(terr_dyn(&tmap));
                    ar.update_polar_terrain(&x.gs, &x.cfg, &x.polar, &x.safety, &x.wind, hmin);
                    let cond = move |t: &AbstractAirspace| condmode == 0 || (t.get_type() as i32) % condmode != 0;
                    ar.synchronise(&master, &cond, &ao, &ad);
                    ar.solve(&ao, &ad, &x.cfg, hceil);
                    if modus == 0 {
                        ar.reset();
                    }
                    ar.synchronise(&master, &cond, &ao2, &ad2);
                    o.pi(ar.airspace_size() as i64);
                    o.sp();
                    let ok = ar.solve(&ao2, &ad2, &x.cfg, hceil2);
                    o.b(ok);
                    o.sp();
                    o.osol(ar.get_solution());
                    o.sp();
                    o.ogv(&ar.intersection(&ao2, &ad2));
                }
            }
            "areset" => {
                master = Airspaces::new();
                o.0.push_str("ok");
            }
            "acircle" => {
                let loc = a.gp();
                let r = a.n();
                acommon(&mut a, AbstractAirspace::new_circle(loc, r), &mut master);
                o.0.push_str("ok");
            }
            "apoly" => {
                let n = a.i();
                let mut pts = Vec::new();
                for _ in 0..n {
                    pts.push(a.gp());
                }
                acommon(&mut a, AbstractAirspace::new_polygon(&pts), &mut master);
                o.0.push_str("ok");
            }
            "aopt" => {
                master.optimise();
                o.0.push_str(&format!("size {}", master.get_size()));
            }
            _ => {
                let _ = &mut a;
                o.0.push_str("UNBEKANNT");
            }
        }
        writeln!(w, "{}", o.0).unwrap();
    }
}
