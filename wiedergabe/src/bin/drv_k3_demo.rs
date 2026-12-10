// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Rust-Treiber k3_demo (Gegenstück zu vergleich/drv_k3_demo.cpp): DemoReplayGlue mit echter Aufgabe im TaskManager.

#[path = "../../bin_common/k3w.rs"]
mod k3w;
use k3w::*;

use engine_glide::{AircraftState, GlidePolar};
use engine_task::TaskEvents;
use engine_task::ordered::{OrderedTask, TaskFactoryType};
use engine_task::ordered::settings::OrderedTaskSettings;
use engine_task::task_behaviour::TaskBehaviour;
use engine_task::task_manager::TaskManager;
use engine_task::waypoint::Waypoint;
use engine_task::{
    CylinderZone, LineSectorZone, ObservationZonePoint, SymmetricSectorZone, TaskPointType, TaskWaypoint,
};
use geo_core::{GeoPoint, SpeedVector};
use math_core::Angle;
use nmea::info::NmeaInfo;
use std::cell::RefCell;
use std::io::{self, BufRead};
use std::rc::Rc;
use wiedergabe::abstract_replay::AbstractReplay;
use wiedergabe::task_accessor::TaskAccessor;
use wiedergabe::demo_replay_glue::{BlackboardView, DemoReplayGlue};

struct NoEvents;
impl TaskEvents for NoEvents {
    fn enter_transition(&mut self, _tp: &TaskWaypoint) {}
    fn exit_transition(&mut self, _tp: &TaskWaypoint) {}
    fn active_advanced(&mut self, _tp: &TaskWaypoint, _i: i32) {}
    fn request_arm(&mut self, _tp: &TaskWaypoint) {}
    fn task_start(&mut self) {}
    fn task_finish(&mut self) {}
}

fn factory_type(x: u32) -> TaskFactoryType {
    match x {
        0 => TaskFactoryType::FAI_GENERAL,
        1 => TaskFactoryType::FAI_TRIANGLE,
        2 => TaskFactoryType::FAI_OR,
        3 => TaskFactoryType::FAI_GOAL,
        4 => TaskFactoryType::RACING,
        5 => TaskFactoryType::AAT,
        6 => TaskFactoryType::MAT,
        7 => TaskFactoryType::MIXED,
        8 => TaskFactoryType::TOURING,
        _ => TaskFactoryType::COUNT,
    }
}

fn make_waypoint(location: GeoPoint, id: u32) -> Rc<Waypoint> {
    let mut wp = Waypoint::new(location);
    wp.id.set(id);
    wp.elevation = ((id * 350) % 1700) as f64;
    wp.has_elevation = true;
    Rc::new(wp)
}

fn leg_point(
    location: GeoPoint,
    radius: f64,
    id: u32,
    tp_type: TaskPointType,
    behaviour: &TaskBehaviour,
    kind: u32,
) -> Rc<engine_task::ordered::OrderedTaskPoint> {
    let wp = make_waypoint(location, id);
    let oz: Box<dyn ObservationZonePoint> =
        if kind & 4 != 0 && (tp_type == TaskPointType::START || tp_type == TaskPointType::FINISH) {
            Box::new(LineSectorZone::new(location, radius))
        } else if kind & 2 != 0 {
            Box::new(SymmetricSectorZone::new(location, radius))
        } else {
            Box::new(CylinderZone::new(location, radius))
        };
    match tp_type {
        TaskPointType::START | TaskPointType::FINISH => {
            engine_task::ordered::OrderedTaskPoint::new(tp_type, oz, wp, behaviour, false)
        }
        _ => {
            if kind & 1 != 0 {
                engine_task::ordered::OrderedTaskPoint::new_aat(oz, wp, behaviour)
            } else {
                engine_task::ordered::OrderedTaskPoint::new_ast(oz, wp, behaviour, false)
            }
        }
    }
}

fn main() {
    let stdin = io::stdin();
    let mut out = String::new();
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let mut a = Args { it: line.split_whitespace() };
        let c = match a.it.next() {
            Some(c) => c,
            None => continue,
        };
        out.clear();
        out.push_str(c);
        out.push(' ');
        if c == "demo" {
            let mc = a.n();
            let bugs = a.n();
            let ballast = a.n();
            let mut tb = TaskBehaviour::default();
            tb.set_defaults();
            tb.task_type_default = factory_type(a.u());
            let mut settings = OrderedTaskSettings::default();
            settings.set_defaults();
            settings.aat_min_time = a.u() as f64;
            settings.start_constraints.max_speed = a.n();
            settings.start_constraints.max_height = a.u();
            settings.finish_constraints.min_height = a.u();
            settings.start_constraints.require_arm = a.b();
            let np = a.u() as usize;
            let mut gp = GlidePolar::new(0.0, bugs, ballast);
            gp.set_mc(mc);
            let mut task = OrderedTask::new(&tb);
            task.set_ordered_task_settings(&settings);
            for i in 0..np {
                let pp = a.gp();
                let rad = a.n();
                let kind = a.u();
                let ty = if i == 0 {
                    TaskPointType::START
                } else if i + 1 == np {
                    TaskPointType::FINISH
                } else if kind & 1 != 0 {
                    TaskPointType::AAT
                } else {
                    TaskPointType::AST
                };
                let p = leg_point(pp, rad, (i + 1) as u32, ty, &tb, kind);
                p.set_ordered_task_settings(&settings);
                task.append(&p);
            }
            task.update_geometry();
            let nav_altitude = a.n();
            let location = a.gp();
            let terrain_valid = a.b();
            let terrain_altitude = a.n();
            let wb = a.n();
            let wn = a.n();
            let nsteps = a.u();
            let nidle = a.u();
            let pflags = a.u();
            let sf = a.n();
            let mode = a.u();
            let swstep = a.u();
            let swmode = a.u();
            let view = BlackboardView {
                nav_altitude,
                location,
                wind: SpeedVector::new(Angle::native(wb), wn),
                terrain_valid,
                terrain_altitude,
            };
            let mut tm = TaskManager::new(&tb, Rc::new(EmptyWps));
            tm.set_task_events(Rc::new(RefCell::new(NoEvents)));
            tm.set_glide_polar(&gp);
            tm.reset();
            let c0 = tm.commit(&task);
            bo(&mut out, c0);
            sp(&mut out);
            tm.get_ordered_task_mut().update_geometry();
            if mode == 1 {
                tm.abort();
            } else if mode == 2 {
                let mut gl = view.location;
                gl.longitude += Angle::native(0.002);
                gl.latitude += Angle::native(0.001);
                bo(&mut out, tm.do_goto(make_waypoint(gl, 99)));
                sp(&mut out);
            }
            let tm = Rc::new(RefCell::new(tm));
            let mut dr = DemoReplayGlue::new(&view, tm.clone());
            if pflags & 1 != 0 {
                dr.demo_mut().parms.set_ideal();
            }
            if pflags & 2 != 0 {
                dr.demo_mut().parms.goto_target = true;
            }
            if pflags & 4 != 0 {
                dr.demo_mut().parms.enable_bestcruisetrack = true;
            }
            if pflags & 8 != 0 {
                dr.demo_mut().autopilot.set_speed_factor(sf);
            }
            if pflags & 16 != 0 {
                dr.demo_mut().parms.turn_speed = 400.0;
            }
            let mut data = NmeaInfo::zeroed();
            data.reset();
            let mut last = AircraftState::blank();
            let mut have_last = false;
            for step in 0..nsteps {
                if step == swstep {
                    let mut t = tm.borrow_mut();
                    if swmode == 1 {
                        t.abort();
                    } else if swmode == 2 {
                        let mut gl = view.location;
                        gl.longitude += Angle::native(0.004);
                        bo(&mut out, t.do_goto(make_waypoint(gl, 98)));
                    } else if swmode == 3 {
                        t.resume();
                    }
                    sp(&mut out);
                }
                let ok = dr.update(&mut data);
                bo(&mut out, ok);
                sp(&mut out);
                di(&mut out, &data);
                sp(&mut out);
                let ap = &dr.demo().autopilot;
                d(&mut out, ap.heading.native_value());
                sp(&mut out);
                num(&mut out, ap.awp);
                sp(&mut out);
                num(&mut out, ap.acstate as u32);
                sp(&mut out);
                let st = *dr.demo().aircraft.get_state();
                da(&mut out, &st);
                sp(&mut out);
                d(&mut out, st.netto_vario);
                sp(&mut out);
                if !ok {
                    break;
                }
                if !have_last {
                    last = st;
                    have_last = true;
                }
                let mut tm = tm.borrow_mut();
                let upd = tm.update(&st, &last);
                bo(&mut out, upd);
                let ot = tm.get_ordered_task();
                let ub_exit = ot.task_size() == 0 || (ot.get_point(0).has_entered() && !ot.get_point(0).has_exited());
                for _ in 0..nidle {
                    let v = if ub_exit { false } else { tm.update_idle(&st) };
                    bo(&mut out, v);
                }
                last = st;
                {
                    let ta = TaskAccessor::new(&mut tm, 300.0);
                    sp(&mut out);
                    bo(&mut out, ta.is_ordered());
                    bo(&mut out, ta.is_empty());
                    bo(&mut out, ta.is_finished());
                    bo(&mut out, ta.is_started());
                    sp(&mut out);
                    num(&mut out, ta.size());
                    sp(&mut out);
                    bo(&mut out, ta.has_entered(0));
                    bo(&mut out, ta.has_entered(1));
                    bo(&mut out, ta.has_entered(5));
                    sp(&mut out);
                    d(&mut out, ta.get_target_height());
                    sp(&mut out);
                    d(&mut out, ta.get_remaining_altitude_difference());
                    sp(&mut out);
                    num(&mut out, ta.get_active_task_point_index());
                }
                sp(&mut out);
                num(&mut out, tm.get_active_task_point_index());
                sp(&mut out);
                let s = tm.get_stats();
                bo(&mut out, s.task_finished);
                sp(&mut out);
                bo(&mut out, s.start.has_started());
                sp(&mut out);
                d(&mut out, s.current_leg.solution_remaining.v_opt);
                sp(&mut out);
                d(&mut out, s.total.solution_remaining.altitude_difference);
                sp(&mut out);
                d(&mut out, if s.current_leg.remaining.is_defined() { s.current_leg.remaining.get_distance() } else { -1.0 });
                sp(&mut out);
            }
        }
        println!("{}", out);
    }
}
