// SPDX-License-Identifier: GPL-2.0-or-later
// Rust-Treiber zu vergleich/drv_k27c_map.cpp: über InputEvents::process_event (also samt Verteilung nach TEXT2EVENT).
use dateileser::treiber::{hx, txt};
use eingabe::input_config::Event;
use eingabe::input_events::{InputEvents, InputHost};
use eingabe::karte::{KartenAufruf, KartenEinstellungen, KartenHost};
use eingabe::tabellen::TEXT2EVENT;
use std::cell::RefCell;
use std::io::{self, BufRead, Write};

#[derive(Default)]
struct Rec {
    log: RefCell<Vec<u8>>,
    e: KartenEinstellungen,
    showmap: bool,
    hasmap: bool,
    active: bool,
    mappan: bool,
    valid: bool,
    list: bool,
    circling: bool,
    panning: bool,
    ox: i32,
    oy: i32,
    scale: i32,
    mapscale: f64,
    vmin: f64,
    dist: f64,
}

impl Rec {
    fn zeile(&self, s: &str) {
        let mut l = self.log.borrow_mut();
        l.extend_from_slice(s.as_bytes());
        l.push(b'\n');
    }
}

fn bits(v: f64) -> String {
    if v.is_nan() { "nan".into() } else { format!("{:016x}", v.to_bits()) }
}

impl KartenHost for Rec {
    fn einstellungen(&mut self) -> &mut KartenEinstellungen {
        &mut self.e
    }
    fn aufruf(&mut self, a: KartenAufruf) {
        use KartenAufruf as A;
        match a {
            A::Meldung(t) => self.zeile(&format!("msg {t}")),
            A::ProfilAutoZoom(b) => self.zeile(&format!("set AutoZoom {}", u8::from(b))),
            A::SetPanAus => self.zeile("setpan 0"),
            A::ActionSendMapSettings(b) => self.zeile(&format!("ai.send {}", u8::from(b))),
            A::XcSendMapSettings(b) => self.zeile(&format!("xc.send {}", u8::from(b))),
            A::TogglePan => self.zeile("togglepan"),
            A::EnterPan => self.zeile("enterpan"),
            A::LeavePan => self.zeile("leavepan"),
            A::SetLocationBildpunkt(x, y) => self.zeile(&format!("setloc {x} {y}")),
            A::SetMapScale(v) => self.zeile(&format!("setscale {}", bits(v))),
            A::QuickRedraw => self.zeile("redraw"),
        }
    }
    fn show_map(&mut self) -> bool {
        self.zeile("showmap");
        self.showmap
    }
    fn has_map(&self) -> bool {
        self.hasmap
    }
    fn active_map_panning(&self) -> Option<bool> {
        self.active.then_some(self.mappan)
    }
    fn projection_valid(&self) -> bool {
        self.valid
    }
    fn screen_origin(&self) -> (i32, i32) {
        (self.ox, self.oy)
    }
    fn fast_scale(&self, v: i32) -> i32 {
        v * self.scale
    }
    fn map_scale(&self) -> f64 {
        self.mapscale
    }
    fn have_scale_list(&self) -> bool {
        self.list
    }
    fn step_map_scale(&self, value: f64, step: i32) -> f64 {
        value * 1.5 + f64::from(step) * 1000.0
    }
    fn circling(&self) -> bool {
        self.circling
    }
    fn is_panning(&self) -> bool {
        self.panning
    }
    fn v_min(&self) -> f64 {
        self.vmin
    }
    fn to_sys_distance(&self, v: f64) -> f64 {
        v * self.dist
    }
}

impl InputHost for Rec {
    fn global_running(&self) -> bool {
        true
    }
    fn is_panning(&self) -> bool {
        self.panning
    }
    fn lua_fire_key(&mut self, _: u32) -> bool {
        false
    }
    fn lua_is_gesture(&mut self, _: &[u8]) -> bool {
        false
    }
    fn lua_fire_gesture(&mut self, _: &[u8]) -> bool {
        false
    }
    fn lua_fire_nmea_event(&mut self, _: u32) -> bool {
        false
    }
    fn lua_fire_glide_computer_event(&mut self, _: u32) -> bool {
        false
    }
    fn event_other(&mut self, name: &str, _: &[u8]) {
        self.zeile(&format!("ANDERE {name}"));
    }
    fn karte(&mut self) -> Option<&mut dyn KartenHost> {
        Some(self)
    }
    fn close_copilot_main_menu(&mut self) {}
    fn open_copilot_main_menu(&mut self) -> bool {
        false
    }
    fn show_quick_menu(&mut self) {}
    fn show_lock_box(&mut self) {}
    fn page_restore(&mut self) {}
    fn show_thermal_assistant(&mut self) {}
    fn show_traffic_radar(&mut self) {}
    fn toggle_force_flarm_radar(&mut self) {}
    fn toggle_suppress_flarm_radar(&mut self) {}
    fn load_flarm_databases(&mut self) {}
    fn get_traffic_widget(&mut self) -> bool {
        false
    }
    fn traffic_widget(&mut self, _: &str) {}
    fn traffic_list_dialog(&mut self) {}
}

fn main() {
    let mut ie = InputEvents::new(Rec::default());
    let out = io::stdout();
    let mut out = out.lock();
    for line in io::stdin().lock().lines() {
        let line = line.unwrap();
        let t: Vec<&str> = line.split(' ').collect();
        let Some(idx) = TEXT2EVENT.iter().position(|e| e.1 == t[0]) else {
            writeln!(out, "BAD").unwrap();
            continue;
        };
        let misc = txt(t[1]);
        let n = |i: usize| t[i].parse::<i32>().unwrap();
        let d = |i: usize| t[i].parse::<f64>().unwrap();
        let r = &mut ie.host;
        r.e = KartenEinstellungen { auto_zoom_enabled: n(2) != 0, circle_zoom_enabled: n(3) != 0 };
        [r.showmap, r.hasmap, r.active, r.mappan, r.valid, r.list, r.circling, r.panning] = std::array::from_fn(|k| n(4 + k) != 0);
        (r.ox, r.oy, r.scale) = (n(12), n(13), n(14));
        (r.mapscale, r.vmin, r.dist) = (d(15), d(16), d(17));
        r.log.borrow_mut().clear();
        ie.config.events = vec![Event { event: 0, misc: Vec::new(), next: 0 }, Event { event: idx as u16, misc, next: 0 }];
        ie.process_event(1);
        let r = &ie.host;
        let log = r.log.borrow();
        let h = if log.is_empty() { "-".into() } else { hx(&log) };
        writeln!(out, "{} {} | {h}", u8::from(r.e.auto_zoom_enabled), u8::from(r.e.circle_zoom_enabled)).unwrap();
    }
}
