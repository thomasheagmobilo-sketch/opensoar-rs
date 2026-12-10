// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber k9_monitor (Rust-Seite); Format siehe vergleich/drv_k9_monitor.cpp.
use basis_core::TimeStamp;
use computer::settings::WindSettings;
use computer::state::{DerivedInfo, MoreData};
use engine_airspace::abstract_airspace::AbstractAirspace;
use engine_airspace::intercept_solution::AirspaceInterceptSolution;
use engine_airspace::warning::WarningState;
use engine_task::ordered::abstract_task_factory::TaskFactory;
use engine_task::ordered::settings::OrderedTaskSettings;
use engine_task::ordered::task_advance::TaskAdvance;
use engine_task::ordered::{OrderedTask, TaskFactoryType};
use engine_task::task_behaviour::TaskBehaviour;
use engine_task::task_manager::TaskManager;
use engine_task::TaskType;
use engine_trace_wp::waypoint::{Waypoint, WaypointPtr, Waypoints, WaypointsAdapter};
use geo_core::GeoPoint;
use math_core::Angle;
use std::cell::RefCell;
use std::io::{BufRead, Write};
use std::rc::Rc;
use ueberwachung::monitor::*;

fn dbl(s: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(s, 16).unwrap_or(0))
}

fn txt(s: &str) -> Vec<u8> {
    let mut r = Vec::new();
    if s == "-" {
        return r;
    }
    let mut i = 0;
    while i + 2 <= s.len() {
        r.push(u8::from_str_radix(&s[i..i + 2], 16).unwrap_or(0));
        i += 2;
    }
    r
}

fn hex(s: &str) -> String {
    if s.is_empty() {
        return "-".to_string();
    }
    s.bytes().map(|b| format!("{:02x}", b)).collect()
}

fn fmt_event(e: &MonEvent) -> Option<String> {
    Some(match e {
        MonEvent::SetCustomBottom(m, b) => {
            let n: Vec<String> = b.iter().map(|x| x.replace(' ', "_")).collect();
            format!("cb:{}:{}", hex(m), n.join(","))
        }
        MonEvent::SetMessage(m) => format!("sm:{}", hex(m)),
        MonEvent::RestoreBottom => "rb".to_string(),
        MonEvent::Message(m) => format!("ms:{}", hex(m)),
        MonEvent::PlaySound(n) => format!("ps:{}", n),
        MonEvent::ResetUserIdle => "ri".to_string(),
        MonEvent::ShowModal(a) => format!("sh:{}", *a as u8),
        MonEvent::AckInside(i) => format!("ai:{}", *i as i64 as i32),
        MonEvent::AckWarning(i) => format!("aw:{}", *i as i64 as i32),
        MonEvent::AckDay(i) => format!("ad:{}", *i as i64 as i32),
        // ohne Gegenstueck in der C++-Referenz (die Lambdas des Originals schreiben nichts); Wirkung steht im Zustand
        MonEvent::TaskArm | MonEvent::TaskInsert(..) => return None,
    })
}

struct Scn {
    w: World,
    all: Option<AllMonitors>,
    pending: Waypoints,
    ptrs: Vec<WaypointPtr>,
}

fn state(s: &Scn) -> String {
    let w = &s.w;
    let all = s.all.as_ref().unwrap();
    let bottom = match &w.bottom {
        None => "-".to_string(),
        Some(b) => format!(
            "{}.{}.{}",
            match b.owner {
                Owner::Arm => 'T',
                Owner::Mat => 'M',
                Owner::Air => 'A',
            },
            hex(&b.message),
            if b.owner == Owner::Air { b.state as u8 } else { 0 }
        ),
    };
    let task = w.tm.get_ordered_task();
    let n = task.task_size();
    let ids: Vec<String> = (0..n).map(|i| task.get_task_point(i as usize).get_waypoint_ptr().id.get().to_string()).collect();
    format!(
        "S{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
        w.now_ns,
        all.airspace_warnings.last.last,
        w.wind.manual_wind_available.last,
        all.task_advance.last_active_index,
        all.task_advance.last_need_to_arm as u8,
        all.mat_task.last_id,
        all.task_constraints.max_start_speed_clock.elapsed(w.now_ns),
        all.limiter.timer.pending as u8,
        if all.limiter.timer.pending { all.limiter.timer.due_ns } else { 0 },
        all.limiter.clock.elapsed(w.now_ns),
        bottom,
        n,
        task.get_active_index(),
        task.get_task_advance().is_armed() as u8,
        if ids.is_empty() { "-".to_string() } else { ids.join("/") }
    )
}

fn vset(s: &mut Scn, k: &str, v: &[&str]) -> bool {
    let w = &mut s.w;
    let u = |i: usize| v.get(i).and_then(|x| x.parse::<u64>().ok()).unwrap_or(0);
    let b = |i: usize| u(i) != 0;
    match k {
        "wc" => w.calculated.wind_available.last = u(0) as u32,
        "mw" => w.wind.manual_wind_available.last = u(0) as u32,
        "al" => w.calculated.airspace_warnings.latest.last = u(0) as u32,
        "nta" => w.calculated.ordered_task_stats.need_to_arm = b(0),
        "ai" => w.calculated.ordered_task_stats.active_index = u(0) as u32,
        "tv" => w.calculated.ordered_task_stats.task_valid = b(0),
        "oz" => w.calculated.ordered_task_stats.inside_oz = b(0),
        "mat" => w.calculated.ordered_task_stats.is_mat = b(0),
        "tf" => w.calculated.ordered_task_stats.task_finished = b(0),
        "hs" => w.calculated.ordered_task_stats.start.time = if b(0) { TimeStamp::new(1.0) } else { TimeStamp::undefined() },
        "tt" => {
            w.calculated.common_stats.task_type = match u(0) {
                1 => TaskType::ORDERED,
                2 => TaskType::ABORT,
                3 => TaskType::GOTO,
                _ => TaskType::NONE,
            }
        }
        "fl" => w.calculated.flight.flying = b(0),
        "gsa" => w.basic.ground_speed_available.last = u(0) as u32,
        "gs" => w.basic.ground_speed = dbl(v[0]),
        "la" => w.basic.location_available.last = u(0) as u32,
        "loc" => w.basic.location = GeoPoint::new(Angle::native(dbl(v[0])), Angle::native(dbl(v[1]))),
        "mgr" => w.airspace_manager = b(0),
        "ptr" => w.has_pointer = b(0),
        "dv" => w.dialog_visible = b(0),
        "ed" => w.enable_airspace_warning_dialog = b(0),
        "top" => {
            w.top = if v.is_empty() || v[0] == "-" {
                None
            } else {
                let idx = u(0) as usize;
                if idx >= w.airspaces.len() {
                    None
                } else {
                    let mut sol = AirspaceInterceptSolution::invalid();
                    sol.elapsed_time = dbl(v[3]);
                    let st = match u(1) {
                        1 => WarningState::Task,
                        2 => WarningState::Filter,
                        3 => WarningState::Glide,
                        4 => WarningState::Inside,
                        _ => WarningState::Clear,
                    };
                    Some(TopWarning { airspace: w.airspaces[idx].clone(), state: st, active: u(2) != 0, solution: sol })
                }
            }
        }
        _ => return false,
    }
    true
}

fn new_scn() -> Scn {
    let tb = TaskBehaviour::default();
    let wps = Rc::new(WaypointsAdapter::new(Waypoints::new()));
    let w = World {
        now_ns: 1_000_000_000,
        basic: MoreData::zeroed(),
        calculated: DerivedInfo::zeroed(),
        wind: WindSettings::zeroed(),
        enable_airspace_warning_dialog: false,
        has_pointer: false,
        dialog_visible: false,
        airspace_manager: false,
        top: None,
        airspaces: Vec::new(),
        tm: TaskManager::new(&tb, wps.clone()),
        wps,
        bottom: None,
        events: Vec::new(),
    };
    Scn { w, all: None, pending: Waypoints::new(), ptrs: Vec::new() }
}

fn run_line(l: &str) -> String {
    let mut s = new_scn();
    let mut out = String::new();
    for t in l.split_whitespace() {
        let mut p = t.split(':');
        let op = p.next().unwrap_or("");
        let a: Vec<&str> = p.collect();
        let mut ok = true;
        match op {
            "v" => ok = !a.is_empty() && vset(&mut s, a[0], &a[1..]),
            "wpt" => {
                let mut wp = Waypoint::new(GeoPoint::new(Angle::native(dbl(a[0])), Angle::native(dbl(a[1]))));
                wp.flags.turn_point = a[2] != "0";
                wp.name = txt(a[3]);
                let ptr = s.pending.append_new(wp);
                s.ptrs.push(ptr);
            }
            "asp" => {
                let mut asp = AbstractAirspace::new_circle(GeoPoint::new(Angle::native(dbl(a[0])), Angle::native(dbl(a[1]))), dbl(a[2]));
                asp.name = String::from_utf8_lossy(&txt(a[3])).into_owned();
                s.w.airspaces.push(Rc::new(RefCell::new(asp)));
            }
            "new" => {
                s.pending.optimise();
                let wps = Rc::new(WaypointsAdapter::new(std::mem::replace(&mut s.pending, Waypoints::new())));
                let tb = TaskBehaviour::default();
                s.w.tm = TaskManager::new(&tb, wps.clone());
                s.w.wps = wps;
                s.all = Some(AllMonitors::new(&s.w));
            }
            "tk" if s.all.is_some() => {
                let tb = TaskBehaviour::default();
                let mut task = OrderedTask::new(&tb);
                task.set_factory(TaskFactoryType::MAT);
                let mut settings = OrderedTaskSettings::default();
                settings.set_defaults();
                settings.start_constraints.max_speed = dbl(a[0]);
                settings.start_constraints.fai_finish = a[1] != "0";
                task.set_ordered_task_settings(&settings);
                let ids: Vec<usize> = if a[3] == "-" { Vec::new() } else { a[3].split(',').map(|x| x.parse().unwrap_or(0)).collect() };
                {
                    let mut factory = TaskFactory::new(&mut task);
                    for (i, id) in ids.iter().enumerate() {
                        let wp = s.w.wps.to_task_ptr(&s.ptrs[*id]);
                        let tp = if i == 0 {
                            factory.create_start(wp)
                        } else if i + 1 == ids.len() {
                            factory.create_finish(wp)
                        } else {
                            factory.create_intermediate(wp)
                        };
                        if let Some(tp) = tp {
                            factory.append(&tp, false);
                        }
                    }
                }
                task.update_geometry();
                s.w.tm.commit(&task);
                let act = a[2].parse::<u32>().unwrap_or(0);
                s.w.tm.get_ordered_task_mut().set_active_task_point(act);
            }
            "cal" if s.all.is_some() => s.all.as_mut().unwrap().on_calculated_update(&s.w),
            "adv" if s.all.is_some() => {
                let ns: i64 = a[0].parse().unwrap_or(0);
                let mut all = s.all.take().unwrap();
                s.w.advance(ns, &mut all);
                s.all = Some(all);
            }
            "chk" if s.all.is_some() => {
                let m: u32 = a[0].parse().unwrap_or(0);
                let all = s.all.as_mut().unwrap();
                if m & 1 != 0 {
                    all.wind.check(&mut s.w);
                }
                if m & 2 != 0 {
                    all.airspace_warnings.check(&mut s.w);
                }
                if m & 4 != 0 {
                    all.task_constraints.check(&mut s.w);
                }
                if m & 8 != 0 {
                    all.task_advance.check(&mut s.w);
                }
                if m & 16 != 0 {
                    all.mat_task.check(&mut s.w);
                }
                if m & 32 != 0 {
                    all.check(&mut s.w);
                }
            }
            "rst" if s.all.is_some() => s.all.as_mut().unwrap().reset(&s.w),
            "clk" if s.all.is_some() => {
                let i: usize = a[0].parse().unwrap_or(0);
                s.all.as_mut().unwrap().click(&mut s.w, i);
            }
            _ => ok = false,
        }
        out.push_str(if ok { op } else { "?" });
        out.push('[');
        let evs: Vec<String> = s.w.events.drain(..).filter_map(|e| fmt_event(&e)).collect();
        out.push_str(&evs.join(","));
        out.push(']');
        if s.all.is_some() {
            out.push_str(&state(&s));
        }
        out.push(' ');
    }
    out
}

fn main() {
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    let mut w = std::io::BufWriter::new(stdout.lock());
    for l in stdin.lock().lines() {
        let l = l.unwrap_or_default();
        let _ = writeln!(w, "{}", run_line(&l));
    }
}
