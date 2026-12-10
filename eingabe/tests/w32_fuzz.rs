// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! w32: Mutanten durch den XCI-Leser, danach alle Modi, Tasten, Gesten, Menüs und Ereignisketten benutzen.
#[path = "../../fuzz_w31/mutator.rs"]
mod mutator;

use eingabe::input_events::{InputEvents, InputHost};
use eingabe::menu::{MenuState, expand_macros};

struct Stumm(u32);

impl InputHost for Stumm {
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
    fn event_other(&mut self, _: &str, _: &[u8]) {
        self.0 += 1;
        assert!(self.0 < 1_000_000, "Ereigniskette ohne Ende");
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
        true
    }
    fn traffic_widget(&mut self, _: &str) {}
    fn traffic_list_dialog(&mut self) {}
}

fn benutze(d: &[u8], mit_vorgaben: bool) -> bool {
    let mut e = InputEvents::new(Stumm(0));
    let mut logs = Vec::new();
    if mit_vorgaben {
        let _ = e.read_file(Some(d), &mut logs);
    } else {
        let _ = eingabe::input_parser::parse_input_file(&mut e.config, d, &mut logs);
    }
    let eigene = e.config.events.len() > 1;
    let state = MenuState { have_task_manager: true, ..MenuState::default() };
    for mode in 0..e.config.modes.len() {
        e.set_mode(mode);
        e.set_flavour(Some(b"x"));
        for key in 0..600 {
            let _ = e.process_key(key);
        }
        for i in 0..64 {
            let it = e.config.get_menu_item(mode, i).clone();
            let _ = e.find_menu_item_by_event(mode, e.overlay_mode(), it.event);
            if let Some(l) = &it.label {
                let mut ziel = [0u8; 100];
                let _ = expand_macros(l, &mut ziel, &state);
                let _ = expand_macros(l, &mut ziel[..3], &state);
            }
            if it.event > 0 && i < 8 {
                e.process_event(it.event);
            }
        }
    }
    let gesten: Vec<Vec<u8>> = e.config.gesture2event.pairs().iter().take(8).map(|(k, _)| k.to_vec()).collect();
    for g in gesten {
        let _ = e.process_gesture(&g);
    }
    for i in 0..64 {
        let _ = e.process_nmea_real(i);
        let _ = e.process_glide_computer_real(i);
    }
    eigene
}

fn xci(d: &[u8]) -> bool {
    benutze(d, false)
}
fn xci_mit_vorgaben(d: &[u8]) -> bool {
    benutze(d, true)
}

const XCI: &[u8] = b"#CLEAR\nmode=default pan\ntype=key\ndata=F1\nevent=Mode pan\nevent=StatusMessage a\\nb\nlabel=L $(CheckFLARM)\nlocation=3\n\n\
mode=infobox\ntype=gesture\ndata=UD\nevent=Traffic zoom in\n\nmode=Menu\ntype=gce\ndata=FLARM_TRAFFIC\nevent=FLARMRadar ForceToggle\n\n\
mode=default.x\ntype=ne\ndata=SQUAT\nevent=Page restore\nlocation=63\nlabel=a\n";

const WOERTER: &[&str] = &[
    "mode=", "type=", "data=", "event=", "label=", "location=", "\n\n", "\n", "key", "gce", "ne", "gesture", "#CLEAR",
    "$(", ")", "\\", "default", "pan", " ", "=", "Mode ", "Traffic ", "\u{feff}", "4294967295", "64",
];

#[test]
fn w32_xci() {
    mutator::fuzz("xci", xci, &[XCI], WOERTER, 400, 30);
}

#[test]
fn w32_xci_mit_vorgaben() {
    mutator::fuzz("xci_vorgaben", xci_mit_vorgaben, &[XCI], WOERTER, 200, 30);
}
