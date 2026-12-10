// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k27_taskobs.cpp (gleiches Zeilenprotokoll).
use eingabe::input_events::{InputEvents, InputHost};
use eingabe::task_event_observer::TaskEventObserver;
use engine_task::unordered::alternate_task::{AlternateList, AlternatePoint};
use engine_task::waypoint::Waypoint;
use geo_core::GeoPoint;
use std::fmt::Write as _;
use std::io::{self, BufRead, Write};
use std::rc::Rc;

/// Oberfläche ohne Wirkung; zeichnet nur die Ereignisse auf, die aus der Warteschlange abgearbeitet werden
struct Rec;

impl InputHost for Rec {
    fn global_running(&self) -> bool { true }
    fn is_panning(&self) -> bool { false }
    fn lua_fire_key(&mut self, _: u32) -> bool { false }
    fn lua_is_gesture(&mut self, _: &[u8]) -> bool { false }
    fn lua_fire_gesture(&mut self, _: &[u8]) -> bool { false }
    fn lua_fire_nmea_event(&mut self, _: u32) -> bool { false }
    fn lua_fire_glide_computer_event(&mut self, _: u32) -> bool { false }
    fn event_other(&mut self, _: &str, _: &[u8]) {}
    fn close_copilot_main_menu(&mut self) {}
    fn open_copilot_main_menu(&mut self) -> bool { false }
    fn show_quick_menu(&mut self) {}
    fn show_lock_box(&mut self) {}
    fn page_restore(&mut self) {}
    fn show_thermal_assistant(&mut self) {}
    fn show_traffic_radar(&mut self) {}
    fn toggle_force_flarm_radar(&mut self) {}
    fn toggle_suppress_flarm_radar(&mut self) {}
    fn load_flarm_databases(&mut self) {}
    fn get_traffic_widget(&mut self) -> bool { false }
    fn traffic_widget(&mut self, _: &str) {}
    fn traffic_list_dialog(&mut self) {}
}

fn main() {
    let stdin = io::stdin();
    let mut out = io::BufWriter::new(io::stdout());
    let mut ie = InputEvents::new(Rec);
    let mut obs = TaskEventObserver::new();
    let mut alts: AlternateList = Vec::new();
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let t: Vec<&str> = line.split(' ').collect();
        let mut calls = String::new();
        match t[0] {
            "obs" => obs = TaskEventObserver::new(),
            "alts" => {
                alts.clear();
                for x in t.iter().skip(1).take(60) {
                    if x.is_empty() {
                        continue;
                    }
                    let mut w = Waypoint::new(GeoPoint::zero());
                    w.id = profile_core::number_parser::parse_unsigned(x.as_bytes(), 10).0;
                    alts.push(AlternatePoint::new(Rc::new(w)));
                }
            }
            "check" => obs.check_alternates(&alts, &mut ie),
            "do" => {
                // Warteschlange abarbeiten; die _real-Funktionen sind wie im C++-Treiber Attrappen, die nur aufzeichnen
                let mut c = String::new();
                let mut c2 = String::new();
                ie.queues.do_queued_events(|g| { let _ = write!(c, " g{}", g); }, |n| { let _ = write!(c2, " n{}", n); });
                calls = c + &c2;
            }
            "clr" => ie.queues.clear_queues(),
            _ => {}
        }
        let mut o = format!("O{} |", calls);
        for q in ie.queues.gce_queue.iter() {
            let _ = write!(o, " {}", q);
        }
        o.push_str(" |");
        for q in ie.queues.nmea_queue.iter() {
            let _ = write!(o, " {}", q);
        }
        let _ = writeln!(out, "{}", o);
    }
}
