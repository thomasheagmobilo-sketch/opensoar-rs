// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! drv_reach (tempo5): Reichweitenfaecher auf terrain_core::RasterMap (Produktionsweg), Gegenstueck zu vergleich/drv_reach.cpp.

use computer::route_planner_glue::RasterMapTerrain;
use engine_glide::{GlidePolar, GlideSettings};
use engine_route::config::{ConfigPolar, ReachMode, RouteMode, RoutePlannerConfig};
use engine_route::flat_triangle_fan::FlatTriangleFanVisitor;
use engine_route::reach_fan::ReachFan;
use engine_route::reach_result::Validity;
use engine_route::route_planner::RoutePlanner;
use engine_route::terrain::RouteTerrain;
use engine_route::terrain_route::TerrainRoute;
use geo_core::flat::FlatGeoPoint;
use geo_core::{AGeoPoint, GeoBounds, GeoPoint, SpeedVector};
use math_core::Angle;
use std::io::{self, BufRead, Write};
use std::rc::Rc;
use terrain_core::map::RasterMap;
use terrain_core::tile::HeightMatrixIn;
use terrain_core::types::RasterLocation;

fn hx(x: f64) -> String {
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

struct FanSum(u64);
impl FlatTriangleFanVisitor for FanSum {
    fn visit_fan(&mut self, origin: FlatGeoPoint, fan: &[FlatGeoPoint]) {
        self.0 = self.0.wrapping_mul(31)
            .wrapping_add(origin.x as u64)
            .wrapping_add((origin.y as u64).wrapping_mul(7))
            .wrapping_add(fan.len() as u64);
        for p in fan {
            self.0 = self.0.wrapping_mul(31).wrapping_add((p.x as u64).wrapping_mul(3)).wrapping_add(p.y as u64);
        }
    }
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

// bench <art> <wiederholungen> <nops>: solvegen/solve/straight je Faecherberechnung, arrivebase/arrive je Zielabfrage
fn bench(a: &mut Args, tmap: &Rc<RasterMapTerrain>) -> String {
    let w = a.s();
    let reps = a.i().max(1);
    let nops: u64 = a.s().parse().unwrap();
    let arrive = w == "arrive" || w == "arrivebase";
    let bb = *tmap.map.cache.get_bounds();
    let (w0, s0) = (bb.get_west().native_value(), bb.get_south().native_value());
    let (dx, dy) = (bb.get_east().native_value() - w0, bb.get_north().native_value() - s0);
    // Kontext: MC 1, Wind 5 m/s, Gelaende, Sicherheitshoehe 150 m, Sicherheitspolare; straight = ohne Umwege
    let line = format!(
        "1 {} {} {} {} {} {} 1 1 0 {} {} 1",
        hx(1.0), hx(1.0), hx(0.0), hx(0.5), hx(1.5), hx(5.0), hx(150.0), if w == "straight" { 1 } else { 2 }
    );
    let x = read_ctx(&mut Args { it: line.split_whitespace() });
    let mut tr = RoutePlanner::<TerrainRoute>::new_terrain();
    tr.reset();
    tr.set_terrain(Some(tmap.clone() as Rc<dyn RouteTerrain>));
    tr.update_polar_terrain(&x.gs, &x.cfg, &x.polar, &x.safety, &x.wind, 0);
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
        let fixed = if arrive {
            tr.solve_reach(&AGeoPoint::new(geo(0.5, 0.5), 3000.0), &x.cfg, 0, true, false)
        } else {
            ReachFan::new()
        };
        let t0 = std::time::Instant::now();
        for _ in 0..nops {
            let (fx, fy, fz) = (rnd(), rnd(), rnd());
            if arrive {
                let d = AGeoPoint::new(geo(0.3 + 0.4 * fx, 0.3 + 0.4 * fy), (fz * 1500.0) as i32 as f64);
                if w == "arrivebase" {
                    sink = sink.wrapping_add(d.altitude as i64 as u64);
                    continue;
                }
                let v = match fixed.find_positive_arrival(&d, tr.d.get_reach_polar()) {
                    Some(r) => (r.direct as u64).wrapping_mul(7)
                        .wrapping_add(r.terrain_valid as u64)
                        .wrapping_add(if r.terrain_valid != Validity::INVALID { r.terrain as u64 } else { 0 }),
                    None => 1,
                };
                sink = sink.wrapping_mul(31).wrapping_add(v);
            } else {
                let o = AGeoPoint::new(geo(0.25 + 0.5 * fx, 0.25 + 0.5 * fy), (2000 + (fz * 1500.0) as i32) as f64);
                if w == "solvegen" {
                    sink = sink.wrapping_add(o.altitude as i64 as u64);
                    continue;
                }
                let fan = tr.solve_reach(&o, &x.cfg, 0, true, false);
                let mut fs = FanSum(0);
                fan.accept_in_range(&bb, &mut fs);
                sink = sink.wrapping_mul(31).wrapping_add(fs.0).wrapping_add(fan.get_terrain_base() as u64);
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
            let r = bench(&mut a, tmap.as_ref().expect("tmap fehlt"));
            writeln!(w, "{}", r).unwrap();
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
                let v: Vec<u32> = (0..6).map(|_| a.i() as u32).collect();
                let b = [a.n(), a.n(), a.n(), a.n()];
                tmap = Some(Rc::new(RasterMapTerrain::new(build_map((v[0], v[1]), (v[2], v[3]), v[4], v[5], b))));
                o.0.push_str("ok");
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
            _ => o.0.push_str("unbekannt"),
        }
        writeln!(w, "{}", o.0).unwrap();
    }
}
