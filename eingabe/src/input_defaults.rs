// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project): src/Input/InputDefaults.cpp
// Die Tabellen stehen in tabellen.rs (erzeugt aus den Kopfdateien von tools/xci2cpp.pl).

use crate::input_config::{Event, InputConfig};
use crate::input_keys::DEFAULT_KEY_MASK;
use crate::tabellen::*;

/// InputEvents::LoadDefaults() = SetDefaults() + apply_defaults() mit den eingebauten Tabellen
pub fn load_defaults(config: &mut InputConfig) {
    config.set_defaults();
    for m in DEFAULT_MODES.iter() {
        config.append_mode(m);
    }
    config.events.resize(DEFAULT_EVENTS.len() + 1, Event::default());
    for (i, (event, misc, next)) in DEFAULT_EVENTS.iter().enumerate() {
        config.events[i + 1] = Event { event: *event, misc: misc.to_vec(), next: *next };
    }
    for (_mode, event, data) in DEFAULT_GESTURES.iter() {
        config.gesture2event.add(data.as_bytes(), *event as u32);
    }
    for (mode, key, event) in DEFAULT_KEY2EVENT.iter() {
        config.set_key_event(*mode as usize, key & DEFAULT_KEY_MASK, *event as u32);
    }
    for (_mode, key, event) in DEFAULT_GC2EVENT.iter() {
        config.gc2event[*key as usize] = *event as i16;
    }
    for (_mode, key, event) in DEFAULT_N2EVENT.iter() {
        config.n2event[*key as usize] = *event as i16;
    }
    for (mode, location, event, label) in DEFAULT_LABELS.iter() {
        config.append_menu(*mode as usize, label, *location as u32, *event as u32);
    }
}
