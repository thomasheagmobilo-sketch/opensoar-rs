// SPDX-License-Identifier: GPL-2.0-or-later
// Gemeinsamer Rust-Treiber zu vergleich/k27b_common.hpp: eine Zeile = ein Ereignis mit vollständigem Ausgangszustand,
// ausgeführt über InputEvents::process_event (also samt Verteilung nach TEXT2EVENT).
use dateileser::treiber::{hx, txt};
use eingabe::aktionen::{AdvanceZustand, AktionHost, Aufruf, AufgabenModus, Einstellungen, StartWerte};
use eingabe::input_config::Event;
use eingabe::input_events::{InputEvents, InputHost};
use eingabe::tabellen::TEXT2EVENT;
use std::fmt::Write as _;
use std::io::{self, BufRead, Write};

#[derive(Default)]
struct Rec {
    log: Vec<u8>,
    e: Einstellungen,
    tm: bool,
    adv: u32,
    mode: u32,
    checkord: bool,
    locav: bool,
    wpok: bool,
    taskok: bool,
    started: bool,
    alt: f64,
    gs: f64,
    time: f64,
    utc: i32,
    mc: f64,
    vstep: f64,
    saveok: bool,
    warn: u32,
    soon: bool,
    pad: usize,
}

impl Rec {
    fn zeile(&mut self, s: &str) {
        self.log.extend_from_slice(s.as_bytes());
        self.log.push(b'\n');
    }
    fn mit(&mut self, s: &str, arg: &[u8]) {
        self.log.extend_from_slice(s.as_bytes());
        self.log.push(b' ');
        self.log.extend_from_slice(arg);
        self.log.push(b'\n');
    }
    fn fmt(&self, art: char, v: f64) -> Vec<u8> {
        let mut s = format!("{art}{:016x}", v.to_bits()).into_bytes();
        s.extend(std::iter::repeat_n(b'x', self.pad));
        s
    }
}

fn f(v: f64) -> String {
    format!("{:016x}", v.to_bits())
}

impl AktionHost for Rec {
    fn einstellungen(&mut self) -> &mut Einstellungen {
        &mut self.e
    }
    fn aufruf(&mut self, a: Aufruf<'_>) {
        use Aufruf as A;
        match a {
            A::Meldung(t, None) => self.mit("msg", t.as_bytes()),
            A::Meldung(t, Some(d)) => {
                let mut v = t.as_bytes().to_vec();
                v.push(b'|');
                v.extend_from_slice(d);
                self.mit("msg2", &v);
            }
            A::ProfilSetzen(k, v) => self.zeile(&format!("set {k} {v}")),
            A::ActionSendMapSettings(b) => self.zeile(&format!("ai.send {}", u8::from(b))),
            A::XcSendMapSettings(b) => self.zeile(&format!("xc.send {}", u8::from(b))),
            A::TriggerMapUpdate => self.zeile("mapupdate"),
            A::ForceCalculation => self.zeile("forcecalc"),
            A::LeaseAnfang => self.zeile("lease+"),
            A::LeaseEnde => self.zeile("lease-"),
            A::SetTaskAdvance => self.zeile("setadvance"),
            A::SetArmed(b) => self.zeile(&format!("setarmed {}", u8::from(b))),
            A::ToggleArmed => self.zeile("togglearmed"),
            A::UpdateCommonStatsTask => self.zeile("updatestats"),
            A::GetCommonStats => self.zeile("getstats"),
            A::ReadCommonStats => self.zeile("readstats"),
            A::TaskManagerDialog => self.zeile("taskdialog"),
            A::DoGoto => self.zeile("dogoto"),
            A::OffsetManualMacCready(v) => self.zeile(&format!("offsetmc {}", f(v))),
            A::IncrementActiveTaskPoint(n) => self.zeile(&format!("incr {n}")),
            A::IncrementActiveTaskPointArm(n) => self.zeile(&format!("incrarm {n}")),
            A::Abort => self.zeile("abort"),
            A::Resume => self.zeile("resume"),
            A::SuspendAnfang => self.zeile("suspend+"),
            A::SuspendEnde => self.zeile("suspend-"),
            A::CheckDuplicateWaypoints => self.zeile("checkdup"),
            A::OptimiseWaypoints => self.zeile("optimise"),
            A::TaskCommit => self.zeile("commit"),
            A::TaskSave(p) => {
                // Original: TaskSave(LocalPath(misc))
                self.mit("localpath", p);
                self.mit("tasksave", p);
            }
            A::ResetTask => self.zeile("resettask"),
            A::VarioConfigure(en, vol) => self.zeile(&format!("vario {} {vol}", u8::from(en))),
            A::SetBugs(v) => self.zeile(&format!("setbugs {}", f(v))),
            A::SetBallast(v) => self.zeile(&format!("setballast {}", f(v))),
            A::SetTaskPolar => self.zeile("settaskpolar"),
            A::ProfilLaden(p) => self.mit("loadfile", p),
            A::ProfilBenutzen => self.zeile("use"),
            A::FehlerAnzeigen(t) => self.mit("error", t.as_bytes()),
            A::LuftraumListe => self.zeile("aslist"),
            A::AlleWarnungenQuittieren => self.zeile("ackall"),
            A::LuftraumWarnDialog => self.zeile("warndialog"),
            A::ToAircraftState => self.zeile("toaircraft"),
            A::VisiblePredicate => self.zeile("visible"),
            A::LuftraumDetails => self.zeile("asdetails"),
        }
    }
    fn has_task_manager(&self) -> bool {
        self.tm
    }
    fn advance_state(&self) -> AdvanceZustand {
        use AdvanceZustand as Z;
        [Z::Manual, Z::Auto, Z::StartArmed, Z::StartDisarmed, Z::TurnArmed, Z::TurnDisarmed][self.adv as usize]
    }
    fn task_mode(&self) -> AufgabenModus {
        use AufgabenModus as M;
        [M::None, M::Ordered, M::Abort, M::Goto][self.mode as usize]
    }
    fn check_ordered_task(&mut self) -> bool {
        self.zeile("checkordered");
        self.checkord
    }
    fn location_available(&self) -> bool {
        self.locav
    }
    fn waypoint_list_dialog(&mut self) -> bool {
        self.zeile("wpdialog");
        self.wpok
    }
    fn load_task(&mut self, misc: &[u8]) -> bool {
        self.mit("localpath", misc);
        self.zeile("gettask");
        self.taskok
    }
    fn start_stats(&self) -> Option<StartWerte> {
        self.started.then_some(StartWerte { altitude: self.alt, ground_speed: self.gs, time: self.time })
    }
    fn glide_mc(&self) -> f64 {
        self.mc
    }
    fn user_vspeed_step(&self) -> f64 {
        self.vstep
    }
    fn to_sys_vspeed(&self, v: f64) -> f64 {
        v * 0.3
    }
    fn format_altitude(&self, v: f64) -> Vec<u8> {
        self.fmt('A', v)
    }
    fn format_speed(&self, v: f64) -> Vec<u8> {
        let mut s = self.fmt('S', v);
        s.push(b'1');
        s
    }
    fn format_vspeed(&self, v: f64, sign: bool) -> Vec<u8> {
        let mut s = self.fmt('V', v);
        s.push(b'0' + u8::from(sign));
        s
    }
    fn format_local_time(&self, time: f64) -> Vec<u8> {
        let mut s = self.fmt('T', time);
        s.extend_from_slice(format!("/{}", self.utc).as_bytes());
        s
    }
    fn temperature_to_user(&self, k: f64) -> f64 {
        k - 273.15
    }
    fn profile_save_file(&mut self, path: &[u8]) -> bool {
        self.mit("savefile", path);
        self.saveok
    }
    fn airspace_warnings_empty(&self) -> Option<bool> {
        match self.warn {
            0 => None,
            w => Some(w == 1),
        }
    }
    fn find_soonest_airspace(&mut self, mc: f64, minutes: u32) -> bool {
        self.zeile(&format!("findsoonest {} {minutes}", f(mc)));
        self.soon
    }
}

impl InputHost for Rec {
    fn global_running(&self) -> bool {
        true
    }
    fn is_panning(&self) -> bool {
        false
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
    fn event_other(&mut self, name: &str, misc: &[u8]) {
        self.mit(name, misc);
    }
    fn aktionen(&mut self) -> Option<&mut dyn AktionHost> {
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

pub fn lauf() {
    let mut ie = InputEvents::new(Rec::default());
    let mut out = io::BufWriter::new(io::stdout().lock());
    for line in io::stdin().lock().lines() {
        let line = line.expect("Eingabe");
        let t: Vec<&str> = line.split(' ').collect();
        let Some(idx) = TEXT2EVENT.iter().position(|e| e.1 == t[0]) else {
            writeln!(out, "BAD").expect("Ausgabe");
            continue;
        };
        let misc = txt(t[1]);
        let mut i = 1;
        let mut s = || {
            i += 1;
            t[i]
        };
        macro_rules! n {
            () => {
                s().parse().expect("Zahl")
            };
        }
        macro_rules! b {
            () => {
                s() == "1"
            };
        }
        let h = &mut ie.host;
        h.log.clear();
        h.tm = b!();
        h.adv = n!();
        h.mode = n!();
        h.checkord = b!();
        h.locav = b!();
        h.wpok = b!();
        h.taskok = b!();
        h.started = b!();
        h.alt = n!();
        h.gs = n!();
        h.time = n!();
        h.utc = n!();
        h.mc = n!();
        h.vstep = n!();
        h.saveok = b!();
        h.warn = n!();
        h.soon = b!();
        h.pad = n!();
        h.e = Einstellungen::default();
        h.e.vario_enabled = b!();
        h.e.vario_volume = n!();
        h.e.sound_deadband = n!();
        h.e.trail_length = n!();
        h.e.topography_enabled = b!();
        h.e.terrain_enable = b!();
        h.e.label_selection = n!();
        h.e.altitude_mode = n!();
        h.e.cruise_orientation = n!();
        h.e.circling_orientation = n!();
        h.e.airspace_enable = b!();
        h.e.auto_mc = b!();
        h.e.bugs = n!();
        h.e.ballast = n!();
        h.e.forecast_temperature = n!();
        ie.config.events = vec![
            Event { event: 0, misc: Vec::new(), next: 0 },
            Event { event: idx as u16, misc, next: 0 },
        ];
        ie.process_event(1);
        let h = &ie.host;
        let e = &h.e;
        let mut o = String::new();
        for v in [
            u8::from(e.vario_enabled),
            e.vario_volume,
            e.sound_deadband,
            e.trail_length,
            u8::from(e.topography_enabled),
            u8::from(e.terrain_enable),
            e.label_selection,
            e.altitude_mode,
            e.cruise_orientation,
            e.circling_orientation,
            u8::from(e.airspace_enable),
            u8::from(e.auto_mc),
            u8::from(e.map_file_changed),
            u8::from(e.waypoint_file_changed),
            u8::from(e.airspace_file_changed),
            u8::from(e.airfield_file_changed),
        ] {
            write!(o, "{v} ").expect("String");
        }
        writeln!(out, "{o}{} {} {} | {}", f(e.bugs), f(e.ballast), f(e.forecast_temperature), hx(&h.log))
            .expect("Ausgabe");
    }
}
