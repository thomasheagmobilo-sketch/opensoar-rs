// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k27_input.cpp (gleiches Zeilenprotokoll).
use dateileser::treiber::{hx, txt};
use eingabe::input_events::{InputEvents, InputHost};
use std::fmt::Write as _;
use std::io::{self, BufRead, Write};

#[derive(Default)]
struct Rec {
    log: Vec<u8>,
    running: bool,
    panning: bool,
    map_active: bool,
    open_ok: bool,
    has_traffic: bool,
    lua_key: bool,
    lua_gesture: bool,
    lua_nmea: bool,
    lua_gce: bool,
    lua_isgesture: bool,
    stop_on: Vec<u8>,
    enq_on: Vec<u8>,
    enq_gce: i32,
    pending_enq: Vec<u32>,
}

impl Rec {
    fn rec(&mut self, name: &str, arg: Option<&[u8]>) {
        self.log.extend_from_slice(name.as_bytes());
        if let Some(a) = arg {
            self.log.push(b' ');
            self.log.extend_from_slice(a);
        }
        self.log.push(b'\n');
    }
}

impl InputHost for Rec {
    fn global_running(&self) -> bool {
        self.running
    }
    fn is_panning(&self) -> bool {
        self.panning
    }
    fn lua_fire_key(&mut self, key: u32) -> bool {
        self.rec("Lua::FireKey", Some(key.to_string().as_bytes()));
        self.lua_key
    }
    fn lua_is_gesture(&mut self, g: &[u8]) -> bool {
        self.rec("Lua::IsGesture", Some(g));
        self.lua_isgesture
    }
    fn lua_fire_gesture(&mut self, g: &[u8]) -> bool {
        self.rec("Lua::FireGesture", Some(g));
        self.lua_gesture
    }
    fn lua_fire_nmea_event(&mut self, id: u32) -> bool {
        self.rec("Lua::FireNMEAEvent", Some(id.to_string().as_bytes()));
        self.lua_nmea
    }
    fn lua_fire_glide_computer_event(&mut self, id: u32) -> bool {
        self.rec("Lua::FireGlideComputerEvent", Some(id.to_string().as_bytes()));
        self.lua_gce
    }
    fn event_other(&mut self, name: &str, misc: &[u8]) {
        self.rec(name, Some(misc));
        if !self.stop_on.is_empty() && self.stop_on == name.as_bytes() {
            self.running = false;
        }
        if !self.enq_on.is_empty() && self.enq_on == name.as_bytes() {
            self.pending_enq.push(self.enq_gce as u32);
        }
    }
    fn close_copilot_main_menu(&mut self) {
        if self.map_active {
            self.rec("CloseCoPilotMainMenu", None);
        }
    }
    fn open_copilot_main_menu(&mut self) -> bool {
        if !self.map_active {
            return false;
        }
        self.rec("OpenCoPilotMainMenu", None);
        self.open_ok
    }
    fn show_quick_menu(&mut self) {
        self.rec("dlgQuickMenuShowModal", None);
    }
    fn show_lock_box(&mut self) {
        self.rec("ShowLockBox", None);
    }
    fn page_restore(&mut self) {
        self.rec("PageActions::Restore", None);
    }
    fn show_thermal_assistant(&mut self) {
        self.rec("PageActions::ShowThermalAssistant", None);
    }
    fn show_traffic_radar(&mut self) {
        self.rec("PageActions::ShowTrafficRadar", None);
    }
    fn toggle_force_flarm_radar(&mut self) {
        self.rec("MainWindow::ToggleForceFLARMRadar", None);
    }
    fn toggle_suppress_flarm_radar(&mut self) {
        self.rec("MainWindow::ToggleSuppressFLARMRadar", None);
    }
    fn load_flarm_databases(&mut self) {
        self.rec("LoadFlarmDatabases", None);
    }
    fn get_traffic_widget(&mut self) -> bool {
        self.rec("GetFlavourWidget", Some(b"Traffic"));
        self.has_traffic
    }
    fn traffic_widget(&mut self, op: &str) {
        self.rec(&format!("TrafficWidget::{}", op), None);
    }
    fn traffic_list_dialog(&mut self) {
        self.rec("TrafficListDialog", None);
    }
}

fn num(t: &[&str], i: usize) -> u32 {
    profile_core::number_parser::parse_unsigned(t[i].as_bytes(), 10).0
}

fn main() {
    let stdin = io::stdin();
    let mut out = io::BufWriter::new(io::stdout());
    let mut ie = InputEvents::new(Rec { running: true, enq_gce: -1, ..Default::default() });
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let t: Vec<&str> = line.split(' ').collect();
        let mut o = String::new();
        ie.host.log.clear();
        let nmodes = ie.config.modes.len() as u32;
        match t[0] {
            "reset" => {
                let h = &mut ie.host;
                h.running = true;
                h.panning = false;
                h.map_active = false;
                h.open_ok = false;
                h.has_traffic = false;
                h.lua_key = false;
                h.lua_gesture = false;
                h.lua_nmea = false;
                h.lua_gce = false;
                h.lua_isgesture = false;
                h.stop_on.clear();
                h.enq_on.clear();
                h.enq_gce = -1;
                ie.set_mode(0);
                ie.set_flavour(None);
                o.push('R');
            }
            "host" => {
                let h = &mut ie.host;
                h.running = num(&t, 1) != 0;
                h.panning = num(&t, 2) != 0;
                h.map_active = num(&t, 3) != 0;
                h.open_ok = num(&t, 4) != 0;
                h.has_traffic = num(&t, 5) != 0;
                h.lua_key = num(&t, 6) != 0;
                h.lua_gesture = num(&t, 7) != 0;
                h.lua_nmea = num(&t, 8) != 0;
                h.lua_gce = num(&t, 9) != 0;
                h.lua_isgesture = num(&t, 10) != 0;
                o.push('H');
            }
            "stopon" => {
                ie.host.stop_on = txt(t[1]);
                o.push_str("SO");
            }
            "enqon" => {
                ie.host.enq_on = txt(t[1]);
                ie.host.enq_gce = num(&t, 2) as i32;
                o.push_str("EO");
            }
            "rf" => {
                let file = if t[1] == "nofile" { None } else { Some(txt(t[1])) };
                let mut logs = Vec::new();
                ie.host.rec("OpenConfiguredFile", Some(b"InputFile"));
                let ok = ie.read_file(file.as_deref(), &mut logs).is_ok();
                // OpenConfiguredFile steht im C++-Protokoll vor dem Lesen; hier schon geschrieben
                let mut l = Vec::new();
                for x in &logs {
                    l.extend_from_slice(x);
                    l.push(b'\n');
                }
                let _ = write!(o, "RF {} {} {} {}", if ok { "ok" } else { "exc" }, ie.config.modes.len(), ie.config.events.len(), hx(&l));
            }
            "mode" => {
                if num(&t, 1) < nmodes {
                    ie.set_mode(num(&t, 1) as usize);
                    o.push('M');
                } else {
                    o.push_str("skip");
                }
            }
            "moden" => {
                ie.set_mode_name(&txt(t[1]));
                o.push_str("MN");
            }
            "flavour" => {
                let f = txt(t[1]);
                ie.set_flavour(if t[1] == "nul" { None } else { Some(&f) });
                o.push('F');
            }
            "isflavour" => {
                let f = txt(t[1]);
                let _ = write!(o, "IF {}", ie.is_flavour(if t[1] == "nul" { None } else { Some(&f) }) as i32);
            }
            "isdef" => {
                let _ = write!(o, "ID {}", ie.is_default() as i32);
            }
            "modeid" => {
                let _ = write!(o, "MI {}", ie.get_mode_id());
            }
            "key" => {
                let _ = write!(o, "K {}", ie.process_key(num(&t, 1)) as i32);
            }
            "kname" => {
                let c = eingabe::input_keys::parse_key_code(&txt(t[1]));
                let _ = write!(o, "KN {}", ie.process_key(c) as i32);
            }
            "pkey" => {
                if num(&t, 1) < nmodes {
                    let _ = write!(o, "PK {}", ie.process_key_mode(num(&t, 1) as usize, num(&t, 2)) as i32);
                } else {
                    o.push_str("skip");
                }
            }
            "gest" => {
                let _ = write!(o, "G {}", ie.process_gesture(&txt(t[1])) as i32);
            }
            "isgest" => {
                let _ = write!(o, "IG {}", ie.is_gesture(&txt(t[1])) as i32);
            }
            "proc" => {
                let e = num(&t, 1);
                if e != 0 && (e as usize) < ie.config.events.len() {
                    ie.process_event(e);
                    o.push_str("PE");
                } else {
                    o.push_str("skip");
                }
            }
            "nmea" => {
                let _ = write!(o, "N {}", ie.process_nmea_real(num(&t, 1)) as i32);
            }
            "gce" => {
                let _ = write!(o, "C {}", ie.process_glide_computer_real(num(&t, 1)) as i32);
            }
            "enn" => {
                let _ = write!(o, "EN {}", ie.process_nmea(num(&t, 1)) as i32);
            }
            "eng" => {
                let _ = write!(o, "EG {}", ie.process_glide_computer(num(&t, 1)) as i32);
            }
            "timer" => {
                ie.process_timer();
                o.push('T');
            }
            "showmenu" => {
                ie.show_menu();
                o.push_str("SM");
            }
            "hidemenu" => {
                ie.hide_menu();
                o.push_str("HM");
            }
            "getmenu" => {
                let _ = write!(o, "GM {}", ie.get_menu(&txt(t[1])).map(|x| x as i32).unwrap_or(-1));
            }
            "procall" => {
                o.push_str("PA");
                for e in 1..ie.config.events.len() as u32 {
                    ie.process_event(e);
                }
            }
            "fmiall" => {
                o.push_str("FA");
                for m in 0..nmodes as usize {
                    for ov in 0..nmodes as usize {
                        for e in 0..ie.config.events.len() as u32 {
                            let v = ie.find_menu_item_by_event(m, ov, e);
                            if v >= 0 {
                                let _ = write!(o, " {}:{}:{}={}", m, ov, e, v);
                            }
                        }
                    }
                }
            }
            "fmi" => {
                if num(&t, 1) < nmodes && num(&t, 2) < nmodes {
                    let _ = write!(o, "FM {}", ie.find_menu_item_by_event(num(&t, 1) as usize, num(&t, 2) as usize, num(&t, 3)));
                } else {
                    o.push_str("skip");
                }
            }
            _ => o.push_str("BAD"),
        }
        let pend: Vec<u32> = std::mem::take(&mut ie.host.pending_enq);
        for g in pend {
            ie.process_glide_computer(g);
        }
        let _ = write!(o, " | {} {} {} |", ie.current_mode(), ie.overlay_mode(), if ie.is_flavour(None) { 0 } else { 1 });
        for q in ie.queues.gce_queue.iter() {
            let _ = write!(o, " {}", q);
        }
        o.push_str(" |");
        for q in ie.queues.nmea_queue.iter() {
            let _ = write!(o, " {}", q);
        }
        let _ = write!(o, " | {}", hx(&ie.host.log));
        let _ = writeln!(out, "{}", o);
    }
}
