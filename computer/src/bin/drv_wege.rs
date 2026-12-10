// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber des Differenztests der Wegsuche auf terrain_core (Gegenstück: vergleich/drv_wege.cpp). Eingabe/Ausgabe: je Zeile ein Befehl, f64 als Hex-Bits.
use computer::route_planner_glue::RasterMapTerrain;
use engine_airspace::abstract_airspace::AbstractAirspace;
use engine_airspace::altitude::AirspaceAltitude;
use engine_airspace::class::AirspaceClass;
use engine_airspace::{AirspaceActivity, Airspaces};
use engine_glide::{GlidePolar, GlideSettings};
use engine_route::airspace_route::AirspaceRoute;
use engine_route::config::{ConfigPolar, ReachMode, RouteMode, RoutePlannerConfig};
use engine_route::route_link::{RouteLink, RoutePoint};
use engine_route::route_planner::{Route, RoutePlanner, RoutePlannerCore};
use engine_route::terrain::RouteTerrain;
use engine_route::terrain_route::TerrainRoute;
use geo_core::flat::AFlatGeoPoint;
use geo_core::{AGeoPoint, AltitudeReference, GeoPoint, SpeedVector};
use math_core::Angle;
use std::cell::RefCell;
use std::io::{self, BufRead, Write};
use std::rc::Rc;
use terrain_core::map::RasterMap;
use terrain_core::tile::HeightMatrixIn;
use terrain_core::types::RasterLocation;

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
    /// Kosten und Gitterpunkte je Teilstrecke der Lösung (A* selbst ist nach solve geleert)
    pub fn okost(&mut self, core: &RoutePlannerCore, sol: &Route) {
        self.pi(core.h_min as i64);
        self.sp();
        self.pi(core.h_max as i64);
        for s in sol.windows(2) {
            let a = AFlatGeoPoint::from_point(core.projection.project_integer(&s[0].point), s[0].altitude as i32);
            let b = AFlatGeoPoint::from_point(core.projection.project_integer(&s[1].point), s[1].altitude as i32);
            let l = RouteLink::new(a, b, &core.projection);
            self.sp();
            self.or(&a);
            self.sp();
            self.or(&b);
            self.sp();
            self.pi(l.polar_index as i64);
            self.sp();
            self.pi(core.rpolars_route.calc_time(&l) as i64);
            self.sp();
            self.d(core.rpolars_route.calc_v_height(&l));
        }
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

fn md(a: i64, m: i64) -> i64 {
    ((a % m) + m) % m
}
fn tri(a: i64, p: i64) -> i64 {
    md(a, 2 * p) - p
}
fn synth_height(x: i64, y: i64, mode: u32) -> i16 {
    if mode & 1 != 0 && md((x / 6) * 7 + (y / 6) * 3, 53) == 0 {
        return -32768;
    }
    if mode & 2 != 0 && md((x / 5) + (y / 9) * 2, 31) == 0 {
        return -30500;
    }
    if mode & (1 << 19) != 0 {
        // wege1: um (64,64) spiegelgleiche Formen, ergibt gleich teure Umwege links/rechts
        let (ax, ay) = ((x - 64).abs(), (y - 64).abs());
        let (w, l, hh) = (((mode >> 3) & 15) as i64, 4 * ((mode >> 7) & 31) as i64, 500 * (1 + ((mode >> 12) & 7) as i64));
        return match (mode >> 20) & 3 {
            1 => if ax <= w && ay <= l { hh as i16 } else { 200 },
            2 => if ax <= w && ay > 3 && ay <= l { hh as i16 } else { 200 },
            3 => if md(x, 16) < w && md(y, 16) < w && ax <= l && ay <= l { hh as i16 } else { 200 },
            _ => 300,
        };
    }
    if mode & 4 != 0 {
        // covf: radiale Kämme um (64,64), wie drv_wege.cpp
        let (dx, dy) = (x - 64, y - 64);
        let m = dx.abs() + dy.abs() + 1;
        let q = if dx >= 0 { 64 + (dy * 64) / m } else { 192 - (dy * 64) / m };
        let sec = 1 + ((mode >> 3) & 15) as i64;
        let ridge = if (q / sec) % 2 == 0 { 0 } else { 200 * (1 + ((mode >> 7) & 15) as i64) };
        const STEP: [i64; 4] = [30, 10, 60, 0];
        let mut terr = (m / 8) * STEP[((mode >> 11) & 3) as usize];
        if mode & 8192 != 0 && m > 6 + 2 * ((mode >> 14) & 31) as i64 {
            terr += 3500;
        }
        return (100 + ridge + terr).min(30000) as i16;
    }
    (200 + tri(x + y / 2, 40).abs() * 12 + tri(y - x / 3, 25).abs() * 10 + tri(x * 2 + y * 3, 90).abs() * 3) as i16
}

#[allow(clippy::too_many_arguments)]
fn build_map(size: (u32, u32), ts: (u32, u32), mask: u32, mode: u32, bounds: [f64; 4]) -> RasterMap {
    let mut map = RasterMap::new();
    let (ntx, nty) = (size.0 / ts.0, size.1 / ts.1);
    let c = &mut map.cache;
    c.set_size(RasterLocation::new(size.0, size.1), (ts.0 as u16, ts.1 as u16), RasterLocation::new(ntx, nty));
    c.set_lat_lon_bounds(bounds[0], bounds[1], bounds[2], bounds[3]);
    for ty in 0..nty {
        for tx in 0..ntx {
            let idx = ty * ntx + tx;
            let mut data = Vec::with_capacity((ts.0 * ts.1) as usize);
            for y in 0..ts.1 {
                for x in 0..ts.0 {
                    data.push(synth_height((tx * ts.0 + x) as i64, (ty * ts.1 + y) as i64, mode) as i32);
                }
            }
            let m = HeightMatrixIn { numrows: ts.1, numcols: ts.0, data: &data };
            let (start, end) = (RasterLocation::new(tx * ts.0, ty * ts.1), RasterLocation::new((tx + 1) * ts.0, (ty + 1) * ts.1));
            c.put_overview_tile(idx, start, end, &m);
            if (mask >> (idx & 31)) & 1 != 0 {
                c.tiles.get_linear_mut(idx as usize).set_request();
                c.put_tile_data(idx, &m);
            }
        }
    }
    c.finish_tile_update();
    map.update_projection();
    map
}

// bench <art> <wiederholungen> <nops>: routegen/route je Wegsuche, figen/fi je Sichtschnitt
fn bench(a: &mut Args, tmap: &Rc<RasterMapTerrain>) -> String {
    let w = a.s();
    let reps = a.i().max(1);
    let nops: u64 = a.s().parse().unwrap();
    let bb = *tmap.map.cache.get_bounds();
    let (w0, s0) = (bb.get_west().native_value(), bb.get_south().native_value());
    let (dx, dy) = (bb.get_east().native_value() - w0, bb.get_north().native_value() - s0);
    // Kontext: MC 1, Wind 5 m/s, Gelände, Sicherheitshöhe 150 m
    let mut gs = GlideSettings::new();
    gs.set_defaults();
    let mut polar = GlidePolar::new(0.0, 1.0, 0.0);
    polar.set_mc(1.0);
    let mut safety = GlidePolar::new(0.0, 1.0, 0.0);
    safety.set_mc(0.5);
    let wind = SpeedVector { bearing: Angle::native(1.5), norm: 5.0 };
    let mut cfg = RoutePlannerConfig::default();
    cfg.set_defaults();
    cfg.mode = RouteMode::TERRAIN;
    cfg.safety_height_terrain = 150.0;
    let mut tr = RoutePlanner::<TerrainRoute>::new_terrain();
    tr.reset();
    tr.set_terrain(Some(tmap.clone() as Rc<dyn RouteTerrain>));
    tr.update_polar_terrain(&gs, &cfg, &polar, &safety, &wind, 0);
    let geo = |fx: f64, fy: f64| GeoPoint::new(Angle::native(w0 + fx * dx), Angle::native(s0 + fy * dy));
    let mut times = Vec::new();
    let mut sink: u64 = 0;
    for _ in 0..reps {
        let mut s: u64 = 88172645463325252;
        sink = 0;
        let mut rnd = || {
            s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((s >> 20) % 1000000) as f64 / 1e6
        };
        let t0 = std::time::Instant::now();
        for _ in 0..nops {
            let (a, b, c, d, e) = (rnd(), rnd(), rnd(), rnd(), rnd());
            let o = geo(0.30 + 0.1 * a, 0.35 + 0.3 * b);
            let z = geo(0.55 + 0.1 * c, 0.35 + 0.3 * d);
            let (ho, hz) = (1500 + (e * 1500.0) as i32, 600 + (e * 700.0) as i32);
            if w == "routegen" || w == "figen" {
                sink = sink.wrapping_add(ho as u64).wrapping_add(hz as u64);
            } else if w == "fi" {
                let r = tmap.first_intersection(&o, ho, &z, hz, ho - hz, 5000, 150);
                sink = sink.wrapping_mul(31).wrapping_add(if r.is_valid() { r.height as i64 as u64 } else { 1 });
            } else {
                let ok = tr.solve(&AGeoPoint::new(o, ho as f64), &AGeoPoint::new(z, hz as f64), &cfg, 5000);
                sink = sink.wrapping_mul(31).wrapping_add(ok as u64);
                for p in tr.get_solution() {
                    sink = sink
                        .wrapping_mul(31)
                        .wrapping_add(p.altitude as i64 as u64)
                        .wrapping_add((p.point.longitude.native_value() * 1e7) as i64 as u64);
                }
            }
        }
        times.push(t0.elapsed().as_nanos() as f64 / nops.max(1) as f64);
    }
    times.sort_by(|a, b| a.total_cmp(b));
    format!("BENCH {} {} {}", w, times[times.len() / 2] as i64, sink)
}

fn main() {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut w = io::BufWriter::new(stdout.lock());
    let mut tmap: Option<Rc<RasterMapTerrain>> = None;
    let mut master = Airspaces::new();
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let mut it = line.split_whitespace();
        let c = match it.next() {
            Some(c) => c.to_string(),
            None => continue,
        };
        let mut a = Args { it };
        if c == "finish" {
            continue;
        }
        if c == "bench" {
            writeln!(w, "{}", bench(&mut a, tmap.as_ref().unwrap())).unwrap();
            continue;
        }
        let mut o = Out(String::new());
        o.0.push_str(&c);
        o.0.push(' ');
        let terr_dyn = |t: &Option<Rc<RasterMapTerrain>>| -> Option<Rc<dyn RouteTerrain>> {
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
                    tmap = Some(Rc::new(RasterMapTerrain::new(build_map((sx, sy), (tsx, tsy), mask, mode, [l0, l1, l2, l3]))));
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
                    o.sp();
                    o.okost(&tr.core, tr.get_solution());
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
                        o.sp();
                        o.okost(&tr.core, tr.get_solution());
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
                    o.sp();
                    o.okost(&ar.core, ar.get_solution());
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
                        o.sp();
                        o.okost(&ar.core, ar.get_solution());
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
                    o.sp();
                    o.okost(&tr.core, tr.get_solution());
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
                    o.sp();
                    o.okost(&ar.core, ar.get_solution());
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
