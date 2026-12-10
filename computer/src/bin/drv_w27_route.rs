// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber w27_route: Spiegel von vergleich/drv_w27_route.cpp (Format siehe dort).
#[path = "w27_gemein/mod.rs"]
mod g;

use std::cell::RefCell;
use std::io::{self, BufRead, Write};
use std::rc::Rc;

use basis_core::AtmosphericPressure;
use computer::protected_route_planner::ProtectedRoutePlanner;
use computer::route_planner_glue::{active_airspace_predicate, RasterMapTerrain};
use engine_airspace::abstract_airspace::AbstractAirspace;
use engine_airspace::airspace::AirspacePtr;
use engine_airspace::altitude::AirspaceAltitude;
use engine_airspace::class::AirspaceClass;
use engine_airspace::{AirspaceActivity, AirspaceWarningConfig, AirspaceWarningManager, Airspaces};
use engine_glide::glide_solvers::glide_polar::GlidePolar;
use engine_glide::glide_solvers::glide_settings::GlideSettings;
use engine_route::config::{ReachMode, RouteMode, RoutePlannerConfig};
use engine_route::flat_triangle_fan::FlatTriangleFanVisitor;
use engine_route::terrain::RouteTerrain;
use geo_core::flat::FlatGeoPoint;
use geo_core::{AGeoPoint, AltitudeReference, GeoBounds, SpeedVector};
use math_core::Angle;

struct Fall {
    pool: Vec<AirspacePtr>,
    cfg: AirspaceWarningConfig,
    mgr: Option<AirspaceWarningManager<'static>>,
    terr: Option<Rc<dyn RouteTerrain>>,
    prp: ProtectedRoutePlanner<'static>,
    glide: GlideSettings,
    route: RoutePlannerConfig,
    terrain_an: bool,
}

fn lies_hoehe(t: &mut g::Tok) -> AirspaceAltitude {
    let reference = match t.u() {
        0 => AltitudeReference::AGL,
        1 => AltitudeReference::MSL,
        _ => AltitudeReference::STD,
    };
    AirspaceAltitude { reference, altitude: t.n(), flight_level: t.n(), altitude_above_terrain: t.n() }
}

fn aktiv(code: i32) -> AirspaceActivity {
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

fn klassen(cfg: &mut AirspaceWarningConfig, bits: &str) {
    for (k, ch) in bits.bytes().enumerate().take(cfg.class_warnings.len()) {
        cfg.class_warnings[k] = ch == b'1';
    }
}

fn polar(f: &mut Fall, t: &mut g::Tok) {
    let mc = t.n();
    let wb = t.n();
    let ws = t.n();
    f.route.set_defaults();
    f.route.mode = match t.u() {
        0 => RouteMode::NONE,
        1 => RouteMode::TERRAIN,
        2 => RouteMode::AIRSPACE,
        _ => RouteMode::BOTH,
    };
    f.route.reach_calc_mode = match t.u() {
        0 => ReachMode::OFF,
        1 => ReachMode::STRAIGHT,
        _ => ReachMode::TURNING,
    };
    f.route.allow_climb = t.u() != 0;
    f.route.use_ceiling = t.u() != 0;
    f.route.safety_height_terrain = t.n();
    let hmin = t.i();
    let gp = GlidePolar::new(mc, 1.0, 0.0);
    let wind = SpeedVector::new(Angle::degrees(wb), ws);
    f.prp.set_polars(&f.glide, &f.route, &gp, &gp, &wind, hmin);
}

fn ageo(t: &mut g::Tok) -> AGeoPoint {
    let gp = t.geo();
    let alt = t.n();
    AGeoPoint::new(gp, alt)
}

struct Faecher<'a>(&'a mut Vec<String>);

impl FlatTriangleFanVisitor for Faecher<'_> {
    fn visit_fan(&mut self, origin: FlatGeoPoint, fan: &[FlatGeoPoint]) {
        g::u(self.0, origin.x as u32);
        g::u(self.0, origin.y as u32);
        g::u(self.0, fan.len() as u32);
        for p in fan {
            g::u(self.0, p.x as u32);
            g::u(self.0, p.y as u32);
        }
    }
}

fn neu(t: &mut g::Tok) -> Fall {
    let terrain = t.u() != 0;
    let tmode = t.u();
    let nas = t.u();
    let mut asp = Airspaces::new();
    let mut pool: Vec<AirspacePtr> = Vec::new();
    for k in 0..nas {
        let mut p = if t.u() == 0 {
            let loc = t.geo();
            let r = t.n();
            AbstractAirspace::new_circle(loc, r)
        } else {
            let convex = t.u();
            let n = t.u();
            let pts: Vec<_> = (0..n).map(|_| t.geo()).collect();
            let mut p = AbstractAirspace::new_polygon(&pts);
            if convex != 0 {
                p.make_convex();
            }
            p
        };
        let cls = t.u();
        let typ = t.u();
        let base = lies_hoehe(t);
        let top = lies_hoehe(t);
        let days = t.i();
        p.set_properties(format!("L{k}"), AirspaceClass::from_u8(cls as u8).unwrap(), AirspaceClass::from_u8(typ as u8).unwrap(), base, top);
        p.set_days(aktiv(days));
        let ptr: AirspacePtr = Rc::new(RefCell::new(p));
        pool.push(ptr.clone());
        asp.add(ptr);
    }
    asp.optimise();
    asp.set_flight_levels(AtmosphericPressure::hecto_pascal(t.n()));
    asp.set_activity(aktiv(t.i()));
    let warn = t.u() != 0;
    let mut cfg =
        AirspaceWarningConfig { warning_time: 30, acknowledgement_time: 30, altitude_warning_margin: 100, ..Default::default() };
    klassen(&mut cfg, t.s());
    let asp: &'static Airspaces = Box::leak(Box::new(asp));
    let mgr = warn.then(|| AirspaceWarningManager::new(&cfg, asp));
    let mut glide = GlideSettings::new();
    glide.set_defaults();
    let mut f = Fall {
        pool,
        cfg,
        mgr,
        terr: None,
        prp: ProtectedRoutePlanner::new(asp),
        glide,
        route: RoutePlannerConfig::default(),
        terrain_an: false,
    };
    if terrain {
        let map = g::build_map(128, 128, 32, 32, 0xffff, tmode, 9.0, 11.0, 49.0, 51.0);
        let terr: Rc<dyn RouteTerrain> = Rc::new(RasterMapTerrain::new(map));
        f.terr = Some(terr.clone());
        f.terrain_an = true;
        f.prp.set_terrain(Some(terr));
    }
    polar(&mut f, t);
    f
}

fn schritt(op: &str, t: &mut g::Tok, f: &mut Fall, o: &mut Vec<String>) {
    match op {
        "route" => {
            let dest = ageo(t);
            let start = ageo(t);
            let ceil = t.i();
            if f.terrain_an {
                f.prp.solve_route(f.mgr.as_ref(), &dest, &start, &f.route, ceil);
                let sol = f.prp.route_planner().get_solution();
                g::u(o, sol.len() as u32);
                for p in sol {
                    g::p(o, p.point);
                    g::d(o, p.altitude);
                }
            }
        }
        "reach" => {
            let origin = ageo(t);
            let ceil = t.i();
            let solve = t.u() != 0;
            f.prp.solve_reach(&origin, &f.route, ceil, solve);
        }
        "find" => {
            let r = f.prp.find_positive_arrival(&ageo(t));
            g::b(o, r.is_some());
            if let Some(r) = r {
                g::u(o, r.direct as u32);
                g::u(o, r.terrain as u32);
                g::u(o, r.terrain_valid as u32);
            }
        }
        "accept" => {
            let nw = t.geo();
            let se = t.geo();
            let working = t.u() != 0;
            f.prp.accept_in_range(&GeoBounds::from_nw_se(nw, se), &mut Faecher(o), working);
        }
        "ack" => {
            let k = t.u() as usize;
            let set = t.u() != 0;
            if let (Some(m), Some(a)) = (&mut f.mgr, f.pool.get(k)) {
                m.acknowledge_day(a, set);
            }
        }
        "cfg" => {
            klassen(&mut f.cfg, t.s());
            if let Some(m) = &mut f.mgr {
                m.set_config(&f.cfg);
            }
        }
        "polar" => polar(f, t),
        "base" => g::u(o, f.prp.get_terrain_base() as u32),
        "proj" => {
            let gp = t.geo();
            if !f.prp.is_terrain_reach_empty() {
                let p = f.prp.get_terrain_reach_projection().project_integer(&gp);
                g::u(o, p.x as u32);
                g::u(o, p.y as u32);
            }
        }
        "inter" => {
            let a = ageo(t);
            let b = ageo(t);
            if f.terrain_an {
                g::p(o, f.prp.route_planner().intersection(&a, &b));
            }
        }
        "reset" => f.prp.reset(),
        "clearreach" => f.prp.clear_reach(),
        "terrain" => {
            let an = t.u() != 0;
            f.terrain_an = an && f.terr.is_some();
            f.prp.set_terrain(if f.terrain_an { f.terr.clone() } else { None });
        }
        _ => panic!("unbekannt {op}"),
    }
}

fn main() {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = stdout.lock();
    let mut fall: Option<Fall> = None;
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let mut t = g::Tok(line.split_whitespace());
        let op = t.s();
        if op.is_empty() {
            continue;
        }
        let mut o: Vec<String> = Vec::new();
        if op == "neu" {
            drop(fall.take());
            fall = Some(neu(&mut t));
        } else {
            schritt(op, &mut t, fall.as_mut().unwrap(), &mut o);
        }
        let f = fall.as_mut().unwrap();
        g::b(&mut o, f.prp.is_terrain_reach_empty());
        g::u(&mut o, f.prp.get_terrain_base() as u32);
        g::u(&mut o, f.prp.route_planner().airspace_size());
        for p in &f.pool {
            g::b(&mut o, active_airspace_predicate(f.mgr.as_ref(), &p.borrow()));
        }
        writeln!(out, "{} {}", op, o.join(" ")).unwrap();
        out.flush().unwrap();
    }
}
