// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber w27_ptm: Spiegel von vergleich/drv_w27_ptm.cpp (Format siehe dort).
#[path = "w27_gemein/mod.rs"]
mod g;

use std::cell::RefCell;
use std::io::{self, BufRead, Write};
use std::rc::Rc;

use basis_core::time::rough_time::{RoughTime, RoughTimeSpan};
use basis_core::TimeStamp;
use computer::protected_route_planner::ProtectedRoutePlanner;
use computer::protected_task_manager::ProtectedTaskManager;
use computer::route_planner_glue::RasterMapTerrain;
use engine_airspace::airspaces::Airspaces;
use engine_glide::glide_solvers::glide_polar::GlidePolar;
use engine_glide::navigation::aircraft::AircraftState;
use engine_route::config::{ReachMode, RoutePlannerConfig};
use engine_task::ordered::abstract_task_factory::TaskFactory;
use engine_task::ordered::task_advance::TaskAdvance;
use engine_task::ordered::{OrderedTask, OrderedTaskSettings};
use engine_task::points::task_point_type::TaskPointType;
use engine_task::task_behaviour::TaskBehaviour;
use engine_task::task_manager::TaskManager;
use engine_task::task_type::TaskType;
use engine_trace_wp::waypoint::task_adapter::WaypointsAdapter;
use geo_core::{AGeoPoint, SpeedVector};
use math_core::Angle;

struct Fall {
    tb: TaskBehaviour,
    wps: Rc<WaypointsAdapter>,
    terrain: bool,
    ev: Rc<RefCell<g::EvLog>>,
    prp: ProtectedRoutePlanner<'static>,
    ptm: ProtectedTaskManager,
    last: AircraftState,
    nwp: u32,
}

fn wp(f: &Fall, id: u32) -> Option<engine_task::waypoint::WaypointPtr> {
    f.wps.waypoints().lookup_id(id).map(|p| f.wps.to_task_ptr(&p))
}

fn bau_aufgabe(f: &Fall, fac: u32, ntp: u32, first: u32, ots: &OrderedTaskSettings) -> OrderedTask {
    let mut task = OrderedTask::new(&f.tb);
    task.set_factory(g::factory_type(fac));
    task.set_ordered_task_settings(ots);
    {
        let mut factory = TaskFactory::new(&mut task);
        for i in 0..ntp {
            let Some(w) = wp(f, (first + i - 1) % f.nwp + 1) else { continue };
            let tp = if i == 0 {
                factory.create_start(w)
            } else if i + 1 == ntp {
                factory.create_finish(w)
            } else {
                factory.create_intermediate(w)
            };
            if let Some(tp) = tp {
                factory.append(&tp, false);
            }
        }
    }
    task.update_geometry();
    task
}

fn zustand(o: &mut Vec<String>, f: &mut Fall) {
    g::u(o, f.ptm.get_active_waypoint().map_or(0, |w| w.id.get()));
    {
        let s = f.ptm.get_ordered_task_settings();
        let sc = &s.start_constraints;
        let start = sc.open_time_span.start;
        let end = sc.open_time_span.end;
        g::b(o, start.is_valid());
        g::u(o, if start.is_valid() { start.get_minute_of_day() } else { 0 });
        g::b(o, end.is_valid());
        g::u(o, if end.is_valid() { end.get_minute_of_day() } else { 0 });
        g::u(o, sc.pev_start as u32);
        g::u(o, sc.pev_open as u32);
        g::u(o, sc.pev_closed as u32);
        g::b(o, sc.require_arm);
        g::b(o, sc.score_exit);
        g::b(o, sc.fai_finish);
        g::b(o, s.finish_constraints.fai_finish);
        g::u(o, s.aat_min_time as u32);
    }
    {
        let a = f.ptm.exclusive_lease().set_task_advance();
        g::u(o, a.get_state() as u32);
        g::b(o, a.is_armed());
        g::b(o, a.need_to_arm());
    }
    let tm = f.ptm.lease();
    let ot = tm.get_ordered_task();
    g::u(o, ot.task_size());
    g::u(o, ot.get_active_index());
    g::u(o, ot.get_factory_type() as u32);
    for i in 0..ot.task_size() as usize {
        let p = ot.get_task_point(i);
        g::u(o, p.get_waypoint_ptr().id.get());
        g::u(o, p.get_type() as u32);
        g::b(o, p.has_entered());
        g::b(o, p.has_exited());
        g::d(o, if p.has_entered() { p.get_entered_state().time.to_duration() } else { 0.0 });
        g::d(o, if p.has_exited() { p.get_exited_state().time.to_duration() } else { 0.0 });
        g::b(o, p.has_sampled());
        let sp = p.get_search_points();
        g::u(o, sp.len() as u32);
        for x in sp.iter() {
            g::p(o, x.get_location());
        }
        g::d(o, p.elevation());
        if p.get_type() == TaskPointType::AAT {
            g::b(o, p.is_target_locked());
            g::p(o, p.get_target_location());
        }
    }
    let ziele = if ot.task_size() > 0 { ot.task_size() + 1 } else { 0 };
    for i in 0..ziele {
        g::b(o, tm.target_is_locked(i));
        let gp = tm.get_location_target(i);
        g::b(o, gp.is_valid());
        if gp.is_valid() {
            g::p(o, gp);
        }
    }
    {
        let clone = f.ptm.task_clone();
        g::u(o, clone.task_size());
        g::u(o, clone.get_factory_type() as u32);
        for i in 0..clone.task_size() as usize {
            let p = clone.get_task_point(i);
            g::u(o, p.get_waypoint_ptr().id.get());
            g::u(o, p.get_type() as u32);
            g::d(o, p.elevation());
        }
    }
    g::tm_state(o, f.ptm.lease(), &f.ev);
}

fn neu(t: &mut g::Tok, o: &mut Vec<String>) -> Fall {
    let fac = t.u();
    let nwp = t.u();
    let wps = g::lies_wegpunkte(t, nwp);
    let ntp = t.u();
    let mut tb = TaskBehaviour::default();
    tb.set_defaults();
    tb.sector_defaults.start_radius = t.n();
    tb.sector_defaults.turnpoint_radius = t.n();
    tb.sector_defaults.finish_radius = t.n();
    let mut ots = OrderedTaskSettings::default();
    ots.set_defaults();
    ots.start_constraints.require_arm = t.u() != 0;
    ots.start_constraints.score_exit = t.u() != 0;
    ots.start_constraints.fai_finish = t.u() != 0;
    ots.finish_constraints.fai_finish = t.u() != 0;
    ots.start_constraints.max_height = t.u();
    ots.aat_min_time = t.u().into();
    let terrain = t.u() != 0;
    let tmode = t.u();
    let mc = t.n();
    let tm = TaskManager::new(&tb, wps.clone());
    let mut ptm = ProtectedTaskManager::new(tm, &tb);
    let ev = Rc::new(RefCell::new(g::EvLog::default()));
    ptm.exclusive_lease().set_task_events(ev.clone());
    ptm.reset();
    let airspaces: &'static Airspaces = Box::leak(Box::new(Airspaces::new()));
    let mut prp = ProtectedRoutePlanner::new(airspaces);
    if terrain {
        let map = g::build_map(128, 128, 32, 32, 0xffff, tmode, 9.0, 11.0, 49.0, 51.0);
        prp.set_terrain(Some(Rc::new(RasterMapTerrain::new(map))));
    }
    ptm.set_glide_polar(&GlidePolar::new(mc, 1.0, 0.0));
    let mut f = Fall { tb, wps, terrain, ev, prp, ptm, last: AircraftState::blank(), nwp };
    let task = bau_aufgabe(&f, fac, ntp, 1, &ots);
    g::b(o, f.ptm.task_commit(&task));
    f
}

fn schritt(op: &str, t: &mut g::Tok, f: &mut Fall, o: &mut Vec<String>) {
    match op {
        "polar" => {
            let mc = t.n();
            let bugs = t.n();
            let ballast = t.n();
            let valid = t.u() != 0;
            let gp = if valid { GlidePolar::new(mc, bugs, ballast) } else { GlidePolar::invalid() };
            f.ptm.set_glide_polar(&gp);
        }
        "span" => {
            let a = t.i();
            let b = t.i();
            let rt = |m: i32| if m < 0 { RoughTime::invalid() } else { RoughTime::from_minute_of_day(m as u32) };
            f.ptm.set_start_time_span(&RoughTimeSpan::new(rt(a), rt(b)));
        }
        "pev" => {
            let a = t.i();
            let b = t.i();
            let c = t.i();
            f.ptm.set_pev_start_times(a.into(), b.into(), c.into());
        }
        "lock" => {
            let idx = t.u();
            let l = t.u() != 0;
            g::b(o, f.ptm.target_lock(idx, l));
        }
        "inc" => f.ptm.increment_active_task_point(t.i()),
        "incarm" => f.ptm.increment_active_task_point_arm(t.i()),
        "goto" => {
            let w = wp(f, t.u()).unwrap();
            g::b(o, f.ptm.do_goto(w));
        }
        "commit" => {
            let var = t.u();
            let pos = t.u();
            let wpid = t.u();
            let flag = t.u();
            let mut task = f.ptm.task_clone();
            if var == 1 {
                g::b(o, TaskFactory::new(&mut task).remove(pos, false));
            } else if var == 2 {
                let w = wp(f, wpid).unwrap();
                let mut factory = TaskFactory::new(&mut task);
                let ok = match factory.create_intermediate(w) {
                    Some(tp) => factory.insert(&tp, pos, false),
                    None => false,
                };
                g::b(o, ok);
            } else if var == 3 {
                let s = f.ptm.get_ordered_task_settings();
                task = bau_aufgabe(f, if flag != 0 { 1 } else { 0 }, 2 + pos % 4, wpid, &s);
            } else if var == 4 {
                let mut s = task.get_ordered_task_settings().clone();
                s.start_constraints.require_arm = flag != 0;
                s.aat_min_time = (wpid * 600).into();
                s.finish_constraints.fai_finish = (pos & 1) != 0;
                s.start_constraints.fai_finish = (pos & 1) != 0;
                task.set_ordered_task_settings(&s);
            }
            task.update_geometry();
            g::b(o, f.ptm.task_commit(&task));
        }
        "reset" => f.ptm.reset(),
        "resettask" => f.ptm.reset_task(),
        "abort" => f.ptm.exclusive_lease().abort(),
        "resume" => f.ptm.exclusive_lease().resume(),
        "setactive" => f.ptm.exclusive_lease().set_active_task_point(t.u()),
        "arm" => {
            let m = t.u();
            let a = f.ptm.exclusive_lease().set_task_advance();
            if m == 2 {
                g::b(o, a.toggle_armed());
            } else {
                a.set_armed(m != 0);
            }
        }
        "target" => {
            let idx = t.u();
            let gp = t.geo();
            let ov = t.u() != 0;
            g::b(o, f.ptm.exclusive_lease().set_target(idx, gp, ov));
        }
        "route" => {
            let on = t.u() != 0;
            f.ptm.set_route_planner(if on { Some(&f.prp) } else { None });
        }
        "reach" => {
            let gp = t.geo();
            let alt = t.n();
            let ceil = t.n() as i32;
            let solve = t.u() != 0;
            if f.terrain {
                let mut cfg = RoutePlannerConfig::default();
                cfg.set_defaults();
                cfg.reach_calc_mode = ReachMode::TURNING;
                let polar = f.ptm.lease().get_glide_polar().clone();
                if polar.is_valid() {
                    f.prp.set_polars(&f.tb.glide, &cfg, &polar, &polar, &SpeedVector::zero(), 0);
                    f.prp.solve_reach(&AGeoPoint::new(gp, alt), &cfg, ceil, solve);
                }
            }
            g::b(o, f.prp.is_terrain_reach_empty());
        }
        "fly" => {
            let gp = t.geo();
            let alt = t.n();
            let time = t.n();
            let gs = t.n();
            let track = t.n();
            let wb = t.n();
            let ws = t.n();
            let idle = t.u() != 0;
            let mut s = AircraftState::blank();
            s.location = gp;
            s.altitude = alt;
            s.altitude_agl = alt - 200.0;
            s.working_band_fraction = 0.5;
            s.time = TimeStamp::new(time);
            s.ground_speed = gs;
            s.true_airspeed = gs;
            s.vario = 0.0;
            s.netto_vario = 0.0;
            s.g_load = 1.0;
            s.track = Angle::degrees(track);
            s.wind = SpeedVector::new(Angle::degrees(wb), ws);
            s.flying = true;
            if !f.last.time.is_defined() {
                f.last = s;
            }
            let last = f.last;
            g::b(o, f.ptm.exclusive_lease().update(&s, &last));
            // Original-UB (siehe drv_w27_ptm.cpp): aktiver AAT-Punkt am Rand der Aufgabe, UpdateIdle auslassen
            let randpunkt = idle && {
                let lease = f.ptm.exclusive_lease();
                let ordered = lease.get_mode() == TaskType::ORDERED;
                let ot = lease.get_ordered_task();
                let ai = ot.get_active_index();
                ordered
                    && ai < ot.task_size()
                    && ot.get_task_point(ai as usize).get_type() == TaskPointType::AAT
                    && (ai == 0 || ai + 1 == ot.task_size())
            };
            if idle && !randpunkt {
                g::b(o, f.ptm.exclusive_lease().update_idle(&s));
            }
            f.last = s;
        }
        "abfrage" => {}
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
            fall = Some(neu(&mut t, &mut o));
        } else {
            schritt(op, &mut t, fall.as_mut().unwrap(), &mut o);
        }
        zustand(&mut o, fall.as_mut().unwrap());
        writeln!(out, "{} {}", op, o.join(" ")).unwrap();
        out.flush().unwrap();
    }
}
