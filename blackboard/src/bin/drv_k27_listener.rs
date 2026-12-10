// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k27_listener.cpp (gleiches Zeilenprotokoll).
use blackboard::blackboard_listener::{BlackboardListener, ListenerRef};
use blackboard::interface_blackboard::InterfaceBlackboard;
use blackboard::proxy_blackboard_listener::ProxyBlackboardListener;
use blackboard::rate_limited_blackboard_listener::RateLimitedBlackboardListener;
use blackboard::scope_calculated_listener::ScopeCalculatedListener;
use blackboard::scope_gps_listener::ScopeGpsListener;
use blackboard::ui_settings::UiSettings;
use basis_core::TimeStamp;
use computer::settings::ComputerSettings;
use computer::state::{DerivedInfo, MoreData};
use engine_task::stats::common_stats::CommonStats;
use math_core::Angle;
use std::cell::{Cell, RefCell};
use std::io::{self, BufRead, Write};
use std::rc::Rc;

const START: i64 = 1_000_000_000;

fn db(s: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(s, 16).unwrap())
}
fn hx(d: f64) -> String {
    format!("{:016x}", d.to_bits())
}
fn b(x: bool) -> &'static str {
    if x { "1" } else { "0" }
}

type Log = Rc<RefCell<String>>;

struct Rec {
    id: usize,
    ev: Log,
}
impl BlackboardListener for Rec {
    fn on_gps_update(&mut self, bb: &MoreData) {
        self.ev.borrow_mut().push_str(&format!(
            "R{}:G:{},{},{} ",
            self.id,
            hx(bb.info.location.latitude.native_value()),
            hx(bb.info.time.to_duration()),
            hx(bb.info.gps_altitude)
        ));
    }
    fn on_calculated_update(&mut self, bb: &MoreData, c: &DerivedInfo) {
        self.ev.borrow_mut().push_str(&format!("R{}:C:{},{} ", self.id, b(c.flight.flying), hx(bb.info.gps_altitude)));
    }
    fn on_computer_settings_update(&mut self, s: &ComputerSettings) {
        self.ev.borrow_mut().push_str(&format!("R{}:S:{},{} ", self.id, s.average_eff_time, b(s.wind.circling_wind)));
    }
    fn on_ui_settings_update(&mut self, s: &UiSettings) {
        self.ev.borrow_mut().push_str(&format!(
            "R{}:U:{},{},{},{}{}{},{} ",
            self.id,
            s.menu_timeout_s,
            s.scale,
            s.custom_dpi,
            b(s.enable_airspace_warning_dialog),
            b(s.show_menu_button),
            b(s.show_zoom_button),
            s.get_percent_scale()
        ));
    }
}

fn main() {
    let stdin = io::stdin();
    let mut out = io::BufWriter::new(io::stdout());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let ev: Log = Rc::new(RefCell::new(String::new()));
        let now = Rc::new(Cell::new(START));
        let bb = Rc::new(RefCell::new(InterfaceBlackboard::new()));
        let rec: Vec<Rc<RefCell<Rec>>> = (0..4).map(|i| Rc::new(RefCell::new(Rec { id: i, ev: ev.clone() }))).collect();
        let mut rreg = [false; 4];
        let mut px: [Option<ListenerRef>; 2] = [None, None];
        // Erzeugungsreihenfolge = Reihenfolge der Timer-Registrierung im Original
        let mut rl: [Option<Rc<RefCell<RateLimitedBlackboardListener>>>; 2] = [None, None];
        let mut rl_order: Vec<usize> = Vec::new();
        let mut sg: [Option<ScopeGpsListener>; 2] = [None, None];
        let mut sc: [Option<ScopeCalculatedListener>; 2] = [None, None];
        let mut md = MoreData::zeroed();
        let mut dd = DerivedInfo::zeroed();
        let mut cs = CommonStats::default();
        let mut o = String::new();
        let rl_ref = |r: &Rc<RefCell<RateLimitedBlackboardListener>>| -> ListenerRef { r.clone() };
        for opl in line.split(';') {
            let t: Vec<&str> = opl.split_whitespace().collect();
            if t.is_empty() {
                continue;
            }
            ev.borrow_mut().clear();
            let ix = |k: usize| -> usize { t[k].parse().unwrap() };
            let nu = |k: usize| -> u32 { t[k].parse().unwrap() };
            match t[0] {
                "ar" => {
                    let k = ix(1);
                    if !rreg[k] {
                        let l: ListenerRef = rec[k].clone();
                        bb.borrow_mut().add_listener(l);
                        rreg[k] = true;
                    }
                }
                "rr" => {
                    let k = ix(1);
                    if rreg[k] {
                        let l: ListenerRef = rec[k].clone();
                        bb.borrow_mut().remove_listener(&l);
                        rreg[k] = false;
                    }
                }
                "ap" => {
                    let i = ix(1);
                    if px[i].is_none() {
                        let target: ListenerRef = rec[ix(2)].clone();
                        let p: ListenerRef = Rc::new(RefCell::new(ProxyBlackboardListener::new(target)));
                        bb.borrow_mut().add_listener(p.clone());
                        px[i] = Some(p);
                    }
                }
                "rp" => {
                    let i = ix(1);
                    if let Some(p) = px[i].take() {
                        bb.borrow_mut().remove_listener(&p);
                    }
                }
                "al" => {
                    let i = ix(1);
                    if rl[i].is_none() {
                        let target: ListenerRef = rec[ix(2)].clone();
                        let r = Rc::new(RefCell::new(RateLimitedBlackboardListener::new(
                            target,
                            now.clone(),
                            t[3].parse().unwrap(),
                            t[4].parse().unwrap(),
                        )));
                        bb.borrow_mut().add_listener(rl_ref(&r));
                        rl[i] = Some(r);
                        rl_order.push(i);
                    }
                }
                "rl" => {
                    let i = ix(1);
                    if let Some(r) = rl[i].take() {
                        bb.borrow_mut().remove_listener(&rl_ref(&r));
                        rl_order.retain(|&x| x != i);
                    }
                }
                "cancel" => {
                    if let Some(r) = &rl[ix(1)] {
                        r.borrow_mut().cancel();
                    }
                }
                "sg" => {
                    let i = ix(1);
                    if sg[i].is_none() {
                        let e = ev.clone();
                        sg[i] = Some(ScopeGpsListener::new(
                            bb.clone(),
                            Box::new(move |m: &MoreData| e.borrow_mut().push_str(&format!("SG{}:{} ", i, hx(m.info.gps_altitude)))),
                        ));
                    }
                }
                "dsg" => sg[ix(1)] = None,
                "sc" => {
                    let i = ix(1);
                    if sc[i].is_none() {
                        let e = ev.clone();
                        sc[i] = Some(ScopeCalculatedListener::new(
                            bb.clone(),
                            Box::new(move |m: &MoreData, c: &DerivedInfo| {
                                e.borrow_mut().push_str(&format!("SC{}:{},{} ", i, hx(m.info.gps_altitude), b(c.flight.flying)))
                            }),
                        ));
                    }
                }
                "dsc" => sc[ix(1)] = None,
                "gps" => {
                    md.info.location.latitude = Angle::native(db(t[1]));
                    md.info.time = TimeStamp::new(db(t[2]));
                    md.info.gps_altitude = db(t[3]);
                    let mut x = bb.borrow_mut();
                    x.read_blackboard_basic(&md);
                    x.broadcast_gps_update();
                }
                "calc" => {
                    dd.flight.flying = nu(1) != 0;
                    let mut x = bb.borrow_mut();
                    x.read_blackboard_calculated(&dd);
                    x.broadcast_calculated_update();
                }
                "common" => {
                    cs.landable_reachable = nu(1) != 0;
                    cs.active_has_next = nu(2) != 0;
                    bb.borrow_mut().read_common_stats(&cs);
                }
                "cset" => {
                    let mut x = bb.borrow_mut();
                    x.computer_settings.average_eff_time = nu(1) as u8;
                    x.computer_settings.wind.circling_wind = nu(2) != 0;
                    x.broadcast_computer_settings_update();
                }
                "readcs" => {
                    let mut s = ComputerSettings::zeroed();
                    s.average_eff_time = nu(1) as u8;
                    s.wind.circling_wind = nu(2) != 0;
                    bb.borrow_mut().read_computer_settings(&s);
                }
                "uiset" => {
                    let mut x = bb.borrow_mut();
                    x.ui_settings = UiSettings {
                        menu_timeout_s: nu(1),
                        scale: nu(2),
                        custom_dpi: nu(3),
                        enable_airspace_warning_dialog: nu(4) != 0,
                        show_menu_button: nu(5) != 0,
                        show_zoom_button: nu(6) != 0,
                    };
                    x.broadcast_ui_settings_update();
                }
                "adv" => {
                    let target = now.get() + t[1].parse::<i64>().unwrap();
                    loop {
                        let mut best: Option<(usize, i64)> = None;
                        for &i in &rl_order {
                            if let Some(due) = rl[i].as_ref().unwrap().borrow().timer_due()
                                && due <= target
                                && best.is_none_or(|(_, d)| due < d)
                            {
                                best = Some((i, due));
                            }
                        }
                        let Some((i, due)) = best else { break };
                        if due > now.get() {
                            now.set(due);
                        }
                        let x = bb.borrow();
                        rl[i].as_ref().unwrap().borrow_mut().fire_timer(x.basic(), x.calculated());
                    }
                    if target > now.get() {
                        now.set(target);
                    }
                }
                _ => {}
            }
            let x = bb.borrow();
            o += &format!(
                "[{}] now={} B{},{} C{}{}{} S{}{} U{} T",
                ev.borrow(),
                now.get() - START,
                hx(x.basic().info.gps_altitude),
                hx(x.basic().info.location.latitude.native_value()),
                b(x.calculated().flight.flying),
                b(x.calculated().common_stats.landable_reachable),
                b(x.calculated().common_stats.active_has_next),
                x.get_computer_settings().average_eff_time,
                b(x.get_computer_settings().wind.circling_wind),
                x.get_ui_settings().scale
            );
            for r in &rl {
                o += if r.is_some() { " 1" } else { " 0" };
            }
            o += " ;";
        }
        // Aufräumen wie im Original
        sg = [None, None];
        sc = [None, None];
        let _ = (&sg, &sc);
        writeln!(out, "{}", o).unwrap();
    }
}
