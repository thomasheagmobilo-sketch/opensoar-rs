// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project): src/Input/InputEvents.cpp, InputEventsPage.cpp,
// InputEventsThermalAssistant.cpp, InputEventsTraffic.cpp
//
// Nur die Logik (Zustandsänderungen und Aufrufe). Alles, was Oberfläche ist (Fenster, Dialoge, Lua, Karte), läuft über
// das Merkmal `InputHost`. Die file-statischen Zustände des Originals (flavour, current_mode, overlay_mode, input_config
// und die beiden Warteschlangen) liegen hier im Objekt `InputEvents`. Die Ereignisfunktionen, die nicht zu den
// übersetzten Dateien gehören (Map/...), gehen als Name und `misc` an `InputHost::event_other`; Task/Settings/Airspace
// laufen über `crate::aktionen`, wenn `InputHost::aktionen` eine Schnittstelle liefert, Zoom/Pan entsprechend über
// `crate::karte` und `InputHost::karte`.

use crate::aktionen::{self, AktionHost};
use crate::karte::{self, KartenHost};
use crate::input_config::{truncate_static, InputConfig, MAX_MODE_STRING};
use crate::input_defaults::load_defaults;
use crate::input_lookup::{GCE_COUNT, NE_COUNT};
use crate::input_parser::{parse_input_file, UngueltigesUtf8};
use crate::input_queue::{InputQueues, MAX_NMEA_QUEUE};
use crate::tabellen::TEXT2EVENT;

pub const MODE_DEFAULT: usize = 0;
pub const MODE_PAN: usize = 1;

/// Schnittstelle zur Oberfläche (Attrappe im Test, im Original Fenster/Lua/Dialoge)
pub trait InputHost {
    /// `global_running` (Protection.hpp)
    fn global_running(&self) -> bool;
    /// `IsPanning()` (Pan.hpp)
    fn is_panning(&self) -> bool;
    fn lua_fire_key(&mut self, key: u32) -> bool;
    fn lua_is_gesture(&mut self, gesture: &[u8]) -> bool;
    fn lua_fire_gesture(&mut self, gesture: &[u8]) -> bool;
    fn lua_fire_nmea_event(&mut self, id: u32) -> bool;
    fn lua_fire_glide_computer_event(&mut self, id: u32) -> bool;
    /// Ereignisfunktion ohne eigene Übersetzung: Name wie in Text2Event ("eventZoom" usw.)
    fn event_other(&mut self, name: &str, misc: &[u8]);
    /// Schnittstelle für die in `aktionen` übersetzten Ereignisse; None = alle an `event_other`
    fn aktionen(&mut self) -> Option<&mut dyn AktionHost> {
        None
    }
    /// Schnittstelle für die in `karte` übersetzten Ereignisse (Zoom, Pan); None = an `event_other`
    fn karte(&mut self) -> Option<&mut dyn KartenHost> {
        None
    }
    /// `main_window->GetMapIfActive()->CloseCoPilotMainMenu()`, falls eine Karte aktiv ist
    fn close_copilot_main_menu(&mut self);
    /// `map != nullptr && map->OpenCoPilotMainMenu()`
    fn open_copilot_main_menu(&mut self) -> bool;
    /// `dlgQuickMenuShowModal`
    fn show_quick_menu(&mut self);
    /// `ShowLockBox()`
    fn show_lock_box(&mut self);
    /// `PageActions::Restore()`
    fn page_restore(&mut self);
    /// `PageActions::ShowThermalAssistant()`
    fn show_thermal_assistant(&mut self);
    /// `PageActions::ShowTrafficRadar()`
    fn show_traffic_radar(&mut self);
    fn toggle_force_flarm_radar(&mut self);
    fn toggle_suppress_flarm_radar(&mut self);
    /// `LoadFlarmDatabases()`
    fn load_flarm_databases(&mut self);
    /// `GetFlavourWidget("Traffic") != nullptr`
    fn get_traffic_widget(&mut self) -> bool;
    /// Aufruf einer Methode des TrafficWidget (ToggleAutoZoom, ZoomIn, ZoomOut, ToggleNorthUp, OpenDetails, SwitchData)
    fn traffic_widget(&mut self, op: &str);
    /// `TrafficListDialog()`
    fn traffic_list_dialog(&mut self);
}

/// C-Zeichenkette: bis zum ersten NUL
pub fn cstr(b: &[u8]) -> &[u8] {
    match b.iter().position(|&c| c == 0) {
        Some(p) => &b[..p],
        None => b,
    }
}

pub struct InputEvents<H: InputHost> {
    pub host: H,
    pub config: InputConfig,
    pub queues: InputQueues,
    flavour: Option<Vec<u8>>,
    current_mode: usize,
    overlay_mode: usize,
}

impl<H: InputHost> InputEvents<H> {
    pub fn new(host: H) -> Self {
        InputEvents {
            host,
            config: InputConfig::new(),
            queues: InputQueues::new(),
            flavour: None,
            current_mode: MODE_DEFAULT,
            overlay_mode: MODE_DEFAULT,
        }
    }

    pub fn current_mode(&self) -> usize {
        self.current_mode
    }

    pub fn overlay_mode(&self) -> usize {
        self.overlay_mode
    }

    /// `readFile()`: Warteschlangen leeren, Standardwerte laden, dann die Benutzerdatei (falls vorhanden)
    pub fn read_file(&mut self, file: Option<&[u8]>, logs: &mut Vec<Vec<u8>>) -> Result<(), UngueltigesUtf8> {
        self.queues.clear_queues();
        load_defaults(&mut self.config);
        if let Some(data) = file {
            parse_input_file(&mut self.config, data, logs)?;
        }
        Ok(())
    }

    /// `setMode(Mode)`
    pub fn set_mode(&mut self, mode: usize) {
        if mode == self.current_mode {
            return;
        }
        self.current_mode = mode;
        self.update_overlay_mode();
    }

    /// `setMode(const char *)`
    pub fn set_mode_name(&mut self, name: &[u8]) {
        let m = self.config.lookup_mode(cstr(name));
        if m >= 0 {
            self.set_mode(m as usize);
        }
    }

    /// `UpdatePan()`: leer
    pub fn update_pan(&mut self) {}

    /// `SetFlavour()`
    pub fn set_flavour(&mut self, flavour: Option<&[u8]>) {
        if self.flavour.is_none() && flavour.is_none() {
            return;
        }
        self.flavour = flavour.map(|f| cstr(f).to_vec());
        self.update_overlay_mode();
    }

    /// `IsFlavour()`
    pub fn is_flavour(&self, flavour: Option<&[u8]>) -> bool {
        match (&self.flavour, flavour) {
            (None, f) => f.is_none(),
            (Some(_), None) => false,
            (Some(a), Some(b)) => a.as_slice() == cstr(b),
        }
    }

    /// `IsDefault()`
    pub fn is_default(&self) -> bool {
        self.current_mode == MODE_DEFAULT
    }

    /// `getModeID()`
    pub fn get_mode_id(&self) -> usize {
        if self.current_mode == MODE_DEFAULT && self.host.is_panning() {
            return MODE_PAN;
        }
        self.current_mode
    }

    /// `UpdateOverlayMode()`: Name "<Modus>.<Flavour>" (StaticString<MAX_MODE_STRING + 32>), Modus suchen
    fn update_overlay_mode(&mut self) {
        match &self.flavour {
            Some(f) => {
                let mut name = self.config.modes[self.current_mode].clone();
                name.push(b'.');
                name.extend_from_slice(f);
                let name = truncate_static(&name, MAX_MODE_STRING + 32);
                // StaticString::Format endet an einem NUL; Modus- und Flavour-Namen sind C-Zeichenketten
                let m = self.config.lookup_mode(cstr(&name));
                self.overlay_mode = if m >= 0 { m as usize } else { MODE_DEFAULT };
            }
            None => self.overlay_mode = MODE_DEFAULT,
        }
    }

    /// `FindMenuItemByEvent()`
    pub fn find_menu_item_by_event(&self, mode: usize, overlay_mode: usize, event_id: u32) -> i32 {
        let overlay = if overlay_mode != MODE_DEFAULT { Some(&self.config.menus[overlay_mode]) } else { None };
        if let Some(o) = overlay {
            let i = o.find_by_event(event_id);
            if i >= 0 {
                return i;
            }
        }
        let i = self.config.menus[mode].find_by_event(event_id);
        if i >= 0
            && let Some(o) = overlay
            && o.items[i as usize].is_defined()
        {
            return -1;
        }
        i
    }

    /// `ProcessEvent()`
    pub fn process_event(&mut self, event_id: u32) {
        self.process_go(event_id);
    }

    fn key_to_event_mode(&self, mode: usize, key_code: u32) -> u32 {
        self.config.get_key_event(mode, key_code)
    }

    fn key_to_event(&self, mode: usize, overlay_mode: usize, key_code: u32) -> u32 {
        if overlay_mode != MODE_DEFAULT {
            let e = self.key_to_event_mode(overlay_mode, key_code);
            if e > 0 {
                return e;
            }
        }
        self.key_to_event_mode(mode, key_code)
    }

    /// `ProcessKey()`
    pub fn process_key_mode(&mut self, mode: usize, key_code: u32) -> bool {
        if !self.host.global_running() {
            return false;
        }
        if self.host.lua_fire_key(key_code) {
            return true;
        }
        let event_id = self.key_to_event(mode, self.overlay_mode, key_code);
        if event_id == 0 {
            return false;
        }
        self.process_event(event_id);
        true
    }

    /// `processKey()`
    pub fn process_key(&mut self, key_code: u32) -> bool {
        let m = self.get_mode_id();
        self.process_key_mode(m, key_code)
    }

    /// `gesture_to_event()`: Gesture2Event.Get(data, 0) = erster Wert des Schlüssels (Add stellt vorn an)
    fn gesture_to_event(&self, data: &[u8]) -> u32 {
        let key = cstr(data);
        self.config
            .gesture2event
            .pairs()
            .into_iter()
            .find(|(k, _)| *k == key)
            .map(|(_, v)| v)
            .unwrap_or(0)
    }

    /// `IsGesture()`
    pub fn is_gesture(&mut self, data: &[u8]) -> bool {
        self.host.lua_is_gesture(cstr(data)) || self.gesture_to_event(data) != 0
    }

    /// `processGesture()`
    pub fn process_gesture(&mut self, data: &[u8]) -> bool {
        if self.host.lua_fire_gesture(cstr(data)) {
            return true;
        }
        let event_id = self.gesture_to_event(data);
        if event_id != 0 {
            self.process_go(event_id);
            return true;
        }
        false
    }

    /// `processNmea_real()`
    pub fn process_nmea_real(&mut self, ne_id: u32) -> bool {
        if !self.host.global_running() {
            return false;
        }
        if ne_id as usize >= NE_COUNT {
            return false;
        }
        let event_id = self.config.n2event[ne_id as usize];
        if event_id > 0 {
            self.process_go(event_id as u32);
            return true;
        }
        self.host.lua_fire_nmea_event(ne_id)
    }

    /// `processGlideComputer_real()`
    pub fn process_glide_computer_real(&mut self, gce_id: u32) -> bool {
        if !self.host.global_running() {
            return false;
        }
        if gce_id as usize >= GCE_COUNT {
            return false;
        }
        let event_id = self.config.gc2event[gce_id as usize];
        if event_id > 0 {
            self.process_go(event_id as u32);
            return true;
        }
        self.host.lua_fire_glide_computer_event(gce_id)
    }

    /// `processNmea()` (InputQueue.cpp)
    pub fn process_nmea(&mut self, ne_id: u32) -> bool {
        self.queues.process_nmea(ne_id)
    }

    /// `processGlideComputer()` (InputQueue.cpp)
    pub fn process_glide_computer(&mut self, gce_id: u32) -> bool {
        self.queues.process_glide_computer(gce_id)
    }

    /// `processGo()`: Kette über `next`, solange `global_running` gilt
    fn process_go(&mut self, mut eventid: u32) {
        while self.host.global_running() && eventid > 0 {
            let ev = self.config.events[eventid as usize].clone();
            self.call_event(ev.event as usize, &ev.misc);
            eventid = ev.next;
        }
    }

    /// Aufruf der Ereignisfunktion Nr. `idx` aus TEXT2EVENT
    fn call_event(&mut self, idx: usize, misc: &[u8]) {
        let misc = cstr(misc);
        let name = TEXT2EVENT[idx].1;
        match name {
            "eventLockScreen" => self.host.show_lock_box(),
            "eventPage" => {
                if misc == b"restore" {
                    self.host.page_restore();
                }
            }
            "eventThermalAssistant" => self.host.show_thermal_assistant(),
            "eventFLARMRadar" => {
                if misc == b"ForceToggle" {
                    self.host.toggle_force_flarm_radar();
                } else {
                    self.host.toggle_suppress_flarm_radar();
                }
            }
            "eventFlarmTraffic" => self.host.show_traffic_radar(),
            "eventTraffic" => {
                self.host.load_flarm_databases();
                if misc == b"show" {
                    self.host.show_traffic_radar();
                    return;
                }
                if !self.host.get_traffic_widget() {
                    return;
                }
                match misc {
                    b"zoom auto toggle" => self.host.traffic_widget("ToggleAutoZoom"),
                    b"zoom in" => self.host.traffic_widget("ZoomIn"),
                    b"zoom out" => self.host.traffic_widget("ZoomOut"),
                    b"northup toggle" => self.host.traffic_widget("ToggleNorthUp"),
                    b"details" => self.host.traffic_widget("OpenDetails"),
                    b"label toggle" => self.host.traffic_widget("SwitchData"),
                    _ => {}
                }
            }
            "eventFlarmDetails" => {
                self.host.load_flarm_databases();
                self.host.traffic_list_dialog();
            }
            _ => {
                if !self.host.aktionen().is_some_and(|a| aktionen::ausfuehren(a, name, misc))
                    && !self.host.karte().is_some_and(|k| karte::ausfuehren(k, name, misc))
                {
                    self.host.event_other(name, misc);
                }
            }
        }
    }

    /// `HideMenu()`
    pub fn hide_menu(&mut self) {
        self.host.close_copilot_main_menu();
    }

    /// `ShowMenu()`
    pub fn show_menu(&mut self) {
        if self.host.open_copilot_main_menu() {
            return;
        }
        self.host.show_quick_menu();
    }

    /// `GetMenu()`: Index des Menüs (= Modus) oder None
    pub fn get_menu(&self, mode: &[u8]) -> Option<usize> {
        let m = self.config.lookup_mode(cstr(mode));
        if m >= 0 { Some(m as usize) } else { None }
    }

    /// `ProcessTimer()` = `DoQueuedEvents()`: erst die GCE-Schlange (Kopie, danach leer), dann die NMEA-Schlange
    pub fn process_timer(&mut self) {
        let copy = self.queues.gce_queue;
        self.queues.gce_queue = [-1; crate::input_queue::MAX_GCE_QUEUE];
        for &id in copy.iter() {
            if id != -1 {
                self.process_glide_computer_real(id as u32);
            }
        }
        for i in 0..MAX_NMEA_QUEUE {
            if self.queues.nmea_queue[i] != -1 {
                let id = self.queues.nmea_queue[i];
                self.queues.nmea_queue[i] = -1;
                self.process_nmea_real(id as u32);
            }
        }
    }
}
