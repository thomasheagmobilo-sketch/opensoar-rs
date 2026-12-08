// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project): src/Input/InputConfig.hpp/.cpp, src/Menu/MenuData.hpp/.cpp
// und der Teil von util/RadixTree.hpp, den die Gesten-Tabelle braucht (Add, Remove, alle Paare in Schlüsselreihenfolge).

use crate::input_keys::MAX_KEY;
use crate::input_lookup::{GCE_COUNT, NE_COUNT};
use std::collections::BTreeMap;

pub const MAX_MODE: usize = 32;
pub const MAX_MODE_STRING: usize = 24;
pub const MAX_EVENTS: usize = 2048;
pub const MAX_MENU_ITEMS: usize = 64;

/// InputConfig::Event: `event` ist der Index in TEXT2EVENT (statt des Funktionszeigers); 0 mit leerem Text im reservierten Eintrag 0
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Event {
    pub event: u16,
    pub misc: Vec<u8>,
    pub next: u32,
}

/// MenuItem
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MenuItem {
    pub label: Option<Vec<u8>>,
    pub event: u32,
}

impl MenuItem {
    pub fn clear(&mut self) {
        self.label = None;
        self.event = 0;
    }

    pub fn is_defined(&self) -> bool {
        self.event > 0
    }

    /// Enthält die Beschriftung "$(" ?
    pub fn is_dynamic(&self) -> bool {
        match &self.label {
            Some(l) => l.windows(2).any(|w| w == b"$("),
            None => false,
        }
    }
}

/// Menu: 64 Plätze
#[derive(Clone, Debug)]
pub struct Menu {
    pub items: Vec<MenuItem>,
}

impl Default for Menu {
    fn default() -> Self {
        Menu { items: vec![MenuItem::default(); MAX_MENU_ITEMS] }
    }
}

impl Menu {
    pub fn clear(&mut self) {
        for i in self.items.iter_mut() {
            i.clear();
        }
    }

    /// Menu::Add(): Plätze ab 64 werden ignoriert
    pub fn add(&mut self, label: &[u8], location: u32, event_id: u32) {
        if location as usize >= self.items.len() {
            return;
        }
        let item = &mut self.items[location as usize];
        item.label = Some(label.to_vec());
        item.event = event_id;
    }

    /// Menu::FindByEvent(): erster Platz mit diesem Ereignis oder -1
    pub fn find_by_event(&self, event: u32) -> i32 {
        for (i, it) in self.items.iter().enumerate() {
            if it.event == event {
                return i as i32;
            }
        }
        -1
    }
}

/// Gesten-Tabelle (RadixTree<unsigned>): je Schlüssel eine Liste, Add stellt vorn an; Besuch in Schlüsselreihenfolge
#[derive(Clone, Debug, Default)]
pub struct GestureMap {
    map: BTreeMap<Vec<u8>, Vec<u32>>,
}

impl GestureMap {
    pub fn clear(&mut self) {
        self.map.clear();
    }

    pub fn add(&mut self, key: &[u8], value: u32) {
        self.map.entry(key.to_vec()).or_default().insert(0, value);
    }

    /// Remove(key): alle Werte genau dieses Schlüssels
    pub fn remove(&mut self, key: &[u8]) {
        self.map.remove(key);
    }

    /// VisitAllPairs()
    pub fn pairs(&self) -> Vec<(&[u8], u32)> {
        let mut v = Vec::new();
        for (k, vals) in &self.map {
            for &x in vals {
                v.push((k.as_slice(), x));
            }
        }
        v
    }
}

/// Kürzung wie StaticString<cap>::assign (CopyString): höchstens cap-1 Bytes, ohne Rücksicht auf UTF-8
pub fn truncate_static(src: &[u8], cap: usize) -> Vec<u8> {
    src[..src.len().min(cap - 1)].to_vec()
}

pub struct InputConfig {
    /// Modusnamen (höchstens 23 Bytes je Name)
    pub modes: Vec<Vec<u8>>,
    pub key2event: Vec<Vec<u16>>,
    pub gesture2event: GestureMap,
    pub gc2event: [i16; GCE_COUNT],
    pub n2event: [i16; NE_COUNT],
    pub events: Vec<Event>,
    pub menus: Vec<Menu>,
}

impl Default for InputConfig {
    fn default() -> Self {
        Self::new()
    }
}

impl InputConfig {
    /// Wie ein frisch angelegtes Objekt mit anschließendem SetDefaults()
    pub fn new() -> Self {
        let mut c = InputConfig {
            modes: Vec::new(),
            key2event: vec![vec![0u16; MAX_KEY]; MAX_MODE],
            gesture2event: GestureMap::default(),
            gc2event: [0; GCE_COUNT],
            n2event: [0; NE_COUNT],
            events: Vec::new(),
            menus: vec![Menu::default(); MAX_MODE],
        };
        c.set_defaults();
        c
    }

    /// InputConfig::SetDefaults()
    pub fn set_defaults(&mut self) {
        self.modes = vec![b"default".to_vec(), b"pan".to_vec(), b"infobox".to_vec(), b"Menu".to_vec()];
        for m in self.key2event.iter_mut() {
            m.iter_mut().for_each(|k| *k = 0);
        }
        self.gesture2event.clear();
        self.gc2event = [0; GCE_COUNT];
        self.n2event = [0; NE_COUNT];
        // Eintrag 0 ist reserviert: er steht für "kein Ereignis"
        self.events = vec![Event::default()];
        for m in self.menus.iter_mut() {
            m.clear();
        }
    }

    /// LookupMode(): Index oder -1
    pub fn lookup_mode(&self, name: &[u8]) -> i32 {
        for (i, m) in self.modes.iter().enumerate() {
            if name == m.as_slice() {
                return i as i32;
            }
        }
        -1
    }

    /// AppendMode(): -1, wenn die Tabelle voll ist
    pub fn append_mode(&mut self, name: &[u8]) -> i32 {
        if self.modes.len() >= MAX_MODE {
            return -1;
        }
        self.modes.push(truncate_static(name, MAX_MODE_STRING));
        (self.modes.len() - 1) as i32
    }

    /// MakeMode()
    pub fn make_mode(&mut self, name: &[u8]) -> i32 {
        let mode = self.lookup_mode(name);
        if mode < 0 { self.append_mode(name) } else { mode }
    }

    /// AppendEvent(): Index des neuen Eintrags, 0 wenn die Tabelle voll ist
    pub fn append_event(&mut self, event: u16, misc: &[u8], next: u32) -> usize {
        if self.events.len() >= MAX_EVENTS {
            return 0;
        }
        self.events.push(Event { event, misc: misc.to_vec(), next });
        self.events.len() - 1
    }

    pub fn append_menu(&mut self, mode_id: usize, label: &[u8], location: u32, event_id: u32) {
        self.menus[mode_id].add(label, location, event_id);
    }

    /// GetKeyEvent()
    pub fn get_key_event(&self, mode: usize, key_code: u32) -> u32 {
        if key_code as usize >= MAX_KEY {
            return 0;
        }
        let k = key_code as usize;
        if mode > 0 && self.key2event[mode][k] != 0 {
            return self.key2event[mode][k] as u32;
        }
        self.key2event[0][k] as u32
    }

    /// SetKeyEvent(): Tasten ab MAX_KEY werden ignoriert
    pub fn set_key_event(&mut self, mode: usize, key_code: u32, event_id: u32) {
        if (key_code as usize) < MAX_KEY {
            self.key2event[mode][key_code as usize] = event_id as u16;
        }
    }

    pub fn get_menu_item(&self, mode: usize, location: usize) -> &MenuItem {
        &self.menus[mode].items[location]
    }
}
