// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Rust-Treiber k3_replay (Gegenstück zu vergleich/drv_k3_replay.cpp): AircraftSim, CatmullRom, IgcReplay, NmeaReplay, Replay.

use basis_core::TimeStamp;
use basis_core::time::period_clock::Stamp;
use engine_glide::{FloatDuration, GlidePolar};
use engine_task::task_behaviour::TaskBehaviour;
use engine_task::task_manager::TaskManager;
use geo_core::SpeedVector;
use math_core::Angle;
use nmea::info::NmeaInfo;
use profile_core::line_reader::BufferedReader;
use std::cell::RefCell;
use std::io::{self, BufRead};
use std::rc::Rc;
use wiedergabe::abstract_replay::AbstractReplay;
use wiedergabe::aircraft_sim::AircraftSim;
use wiedergabe::catmull_rom::CatmullRomInterpolator;
use wiedergabe::demo_replay_glue::{BlackboardView, DemoReplayGlue};
use wiedergabe::igc_replay::IgcReplay;
use wiedergabe::line_reader::LineReader;
use wiedergabe::nmea_replay::NmeaReplay;
use wiedergabe::replay::{Replay, ReplayFactory};

#[path = "../../bin_common/k3w.rs"]
mod k3w;
use k3w::*;

fn owned_reader(content: Vec<u8>) -> Box<dyn LineReader> {
    let leaked: &'static [u8] = Box::leak(content.into_boxed_slice());
    Box::new(BufferedReader::new(leaked))
}

fn make_device(name: &str) -> Option<Box<dyn device_drivers::Device>> {
    match name {
        "flarm" | "leonardo" | "generic" => device_drivers::registry::create(name),
        _ => None,
    }
}

fn run_reader(o: &mut String, r: &mut dyn AbstractReplay) {
    let mut data = NmeaInfo::zeroed();
    data.reset();
    for _ in 0..100000 {
        let ok = r.update(&mut data);
        bo(o, ok);
        if !ok {
            break;
        }
        sp(o);
        di(o, &data);
        sp(o);
    }
}


struct Factory {
    file: Vec<u8>,
    device: String,
    view: BlackboardView,
    tm: Rc<RefCell<TaskManager>>,
}

impl ReplayFactory for Factory {
    fn demo(&mut self) -> Box<dyn AbstractReplay> {
        Box::new(DemoReplayGlue::new(&self.view, self.tm.clone()))
    }
    fn open(&mut self, _path: &str) -> Box<dyn LineReader> {
        owned_reader(self.file.clone())
    }
    fn device(&mut self) -> Option<Box<dyn device_drivers::Device>> {
        make_device(&self.device)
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
        match c {
            "sim" => {
                let mut sim = AircraftSim::new();
                let p0 = a.gp();
                let p1 = a.gp();
                let alt = a.n();
                sim.start(&p0, &p1, alt);
                let ws = a.n();
                let wd = a.a();
                sim.get_state_mut().true_airspeed = a.n();
                sim.get_state_mut().vario = a.n();
                sim.set_wind(ws, wd);
                da(&mut out, sim.get_state());
                sp(&mut out);
                da(&mut out, sim.get_last_state());
                let n = a.u();
                for _ in 0..n {
                    let h = a.a();
                    let ts: FloatDuration = a.n();
                    let r = sim.update(h, ts);
                    sp(&mut out);
                    bo(&mut out, r);
                    sp(&mut out);
                    da(&mut out, sim.get_state());
                    sp(&mut out);
                    da(&mut out, sim.get_last_state());
                }
                sp(&mut out);
                dt(&mut out, sim.get_time());
            }
            "cat" => {
                let mut cri = CatmullRomInterpolator::new(a.n());
                let n = a.u();
                for _ in 0..n {
                    let op = a.u();
                    if op == 0 {
                        cri.reset();
                        sp(&mut out);
                        bo(&mut out, cri.ready());
                    } else if op == 1 {
                        let t = a.n();
                        let p = a.gp();
                        let al = a.n();
                        let pa = a.n();
                        cri.update(TimeStamp::new(t), p, al, pa);
                        sp(&mut out);
                        bo(&mut out, cri.ready());
                    } else {
                        let tq = TimeStamp::new(a.n());
                        sp(&mut out);
                        bo(&mut out, cri.ready());
                        bo(&mut out, cri.need_data(tq));
                        if cri.ready() {
                            sp(&mut out);
                            dt(&mut out, cri.get_min_time());
                            sp(&mut out);
                            dt(&mut out, cri.get_max_time());
                            let r = cri.interpolate(tq);
                            sp(&mut out);
                            dt(&mut out, r.time);
                            sp(&mut out);
                            pr(&mut out, r.location);
                            sp(&mut out);
                            d(&mut out, r.gps_altitude);
                            sp(&mut out);
                            d(&mut out, r.baro_altitude);
                            let v = cri.get_vector(tq);
                            sp(&mut out);
                            d(&mut out, v.distance);
                            sp(&mut out);
                            d(&mut out, v.bearing.native_value());
                        }
                    }
                }
            }
            "igc" => {
                let content = unhex(a.raw());
                let mut r = IgcReplay::new(owned_reader(content));
                run_reader(&mut out, &mut r);
            }
            "nmea" => {
                let dev = a.raw().to_string();
                let content = unhex(a.raw());
                let mut r = NmeaReplay::new(owned_reader(content), make_device(&dev));
                run_reader(&mut out, &mut r);
            }
            "demo" => {
                let nav_altitude = a.n();
                let location = a.gp();
                let terrain_valid = a.b();
                let terrain_altitude = a.n();
                let wb = a.n();
                let wn = a.n();
                let mut tb = TaskBehaviour::default();
                tb.set_defaults();
                let mut tm = TaskManager::new(&tb, Rc::new(EmptyWps));
                let mut gp = GlidePolar::new(0.0, 1.0, 0.0);
                gp.set_mc(1.0);
                tm.set_glide_polar(&gp);
                tm.reset();
                let view = BlackboardView {
                    nav_altitude,
                    location,
                    wind: SpeedVector::new(Angle::native(wb), wn),
                    terrain_valid,
                    terrain_altitude,
                };
                d(&mut out, tm.get_glide_polar().get_v_best_ld());
                sp(&mut out);
                d(&mut out, tm.get_glide_polar().get_v_min());
                sp(&mut out);
                d(&mut out, tm.get_glide_polar().sink_rate(20.0));
                sp(&mut out);
                d(&mut out, tm.get_stats().current_leg.solution_remaining.v_opt);
                sp(&mut out);
                let mut dr = DemoReplayGlue::new(&view, Rc::new(RefCell::new(tm)));
                let mut data = NmeaInfo::zeroed();
                data.reset();
                let n = a.u();
                for _ in 0..n {
                    let ok = dr.update(&mut data);
                    bo(&mut out, ok);
                    sp(&mut out);
                    di(&mut out, &data);
                    sp(&mut out);
                    if !ok {
                        break;
                    }
                }
            }
            "rep" => {
                let dev = a.raw().to_string();
                let nav_altitude = a.n();
                let location = a.gp();
                let terrain_valid = a.b();
                let terrain_altitude = a.n();
                let wb = a.n();
                let wn = a.n();
                let file = unhex(a.raw());
                let mut tb = TaskBehaviour::default();
                tb.set_defaults();
                let mut tm = TaskManager::new(&tb, Rc::new(EmptyWps));
                let mut gp = GlidePolar::new(0.0, 1.0, 0.0);
                gp.set_mc(1.0);
                tm.set_glide_polar(&gp);
                tm.reset();
                let mut f = Factory {
                    file,
                    device: dev,
                    view: BlackboardView {
                        nav_altitude,
                        location,
                        wind: SpeedVector::new(Angle::native(wb), wn),
                        terrain_valid,
                        terrain_altitude,
                    },
                    tm: Rc::new(RefCell::new(tm)),
                };
                let mut rp = Replay::default();
                let mut now: Stamp = 1_000_000_000;
                let mut stops = 0u32;
                let n = a.u();
                for _ in 0..n {
                    let op = a.raw();
                    out.push_str(&format!("| {} ", op));
                    let mut sched: i64 = -2;
                    match op {
                        "S" => {
                            let p = String::from_utf8(unhex(a.raw())).unwrap();
                            let was_active = rp.is_active();
                            rp.start(&p, &mut f);
                            if was_active {
                                stops += 1;
                            }
                            sched = 100_000_000;
                        }
                        "T" => {
                            now = a.ll();
                            let was_active = rp.is_active();
                            let (ret, published) = rp.update(now);
                            if was_active && !rp.is_active() {
                                stops += 1;
                            }
                            bo(&mut out, published.is_some());
                            sp(&mut out);
                            if let Some(p) = &published {
                                di(&mut out, p);
                                sp(&mut out);
                            }
                            sched = if ret {
                                rp.next_schedule_ns()
                            } else if was_active {
                                -1
                            } else {
                                -2
                            };
                        }
                        "C" => rp.set_time_scale(a.n()),
                        "F" => {
                            bo(&mut out, rp.fast_forward(a.n()));
                            sp(&mut out);
                        }
                        "X" => {
                            let was_active = rp.is_active();
                            rp.stop();
                            if was_active {
                                stops += 1;
                                sched = -1;
                            }
                        }
                        _ => {}
                    }
                    let _ = now;
                    bo(&mut out, rp.is_active());
                    sp(&mut out);
                    dt(&mut out, rp.get_virtual_time());
                    sp(&mut out);
                    d(&mut out, rp.get_time_scale());
                    sp(&mut out);
                    num(&mut out, rp.get_filename().len());
                    sp(&mut out);
                    num(&mut out, sched);
                    sp(&mut out);
                    num(&mut out, stops);
                    sp(&mut out);
                    num(&mut out, rp.logger_clears);
                }
            }
            _ => {}
        }
        println!("{}", out);
    }
}
