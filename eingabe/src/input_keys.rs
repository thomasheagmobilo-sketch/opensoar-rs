// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project): src/Input/InputKeys.cpp,
// Tastencodes aus src/ui/event/android/KeyCode.hpp (Android) bzw. src/ui/event/poll/linux/KeyCode.hpp (alle anderen: USE_POLL_EVENT).

#[cfg(target_os = "android")]
mod codes {
    pub const MAX_KEY: usize = 255;
    pub const KEY_UP: u32 = 0x13;
    pub const KEY_DOWN: u32 = 0x14;
    pub const KEY_LEFT: u32 = 0x15;
    pub const KEY_RIGHT: u32 = 0x16;
    pub const KEY_VOLUME_UP: u32 = 0x18;
    pub const KEY_VOLUME_DOWN: u32 = 0x19;
    pub const KEY_TAB: u32 = 0x3d;
    pub const KEY_RETURN: u32 = 0x42;
    pub const KEY_MENU: u32 = 0x52;
    pub const KEY_ESCAPE: u32 = 0x6f;
    pub const KEYCODE_BUTTON_R1: u32 = 0x67;
    pub const KEYCODE_BUTTON_R2: u32 = 0x69;
    pub const KEYCODE_BUTTON_L1: u32 = 0x66;
    pub const KEYCODE_BUTTON_L2: u32 = 0x68;
    pub const KEYCODE_BUTTON_A: u32 = 0x60;
    pub const KEYCODE_BUTTON_B: u32 = 0x61;
    pub const KEYCODE_BUTTON_C: u32 = 0x62;
    pub const KEYCODE_BUTTON_X: u32 = 0x63;
    pub const KEYCODE_BUTTON_Y: u32 = 0x64;
    pub const KEYCODE_BUTTON_Z: u32 = 0x65;
    pub const KEYCODE_MEDIA_NEXT: u32 = 0x57;
    pub const KEYCODE_MEDIA_PREVIOUS: u32 = 0x58;
    pub const KEYCODE_MEDIA_PLAY_PAUSE: u32 = 0x55;
    pub const KEY_F1: u32 = 0x83;
    pub const KEY_F2: u32 = 0x84;
    pub const KEY_F3: u32 = 0x85;
    pub const KEY_F4: u32 = 0x86;
    pub const KEY_F5: u32 = 0x87;
    pub const KEY_F6: u32 = 0x88;
    pub const KEY_F7: u32 = 0x89;
    pub const KEY_F8: u32 = 0x8a;
    pub const KEY_F9: u32 = 0x8b;
    pub const KEY_F10: u32 = 0x8c;
    pub const KEY_F11: u32 = 0x8d;
    pub const KEY_F12: u32 = 0x8e;
    pub const KEY_APP1: u32 = 0x8f;
    pub const KEY_APP2: u32 = 0x90;
    pub const KEY_APP3: u32 = 0x91;
    pub const KEY_APP4: u32 = 0x92;
    pub const KEY_APP5: u32 = 0x93;
    pub const KEY_APP6: u32 = 0x94;
    /// Schlüssel der Standardtabelle sind hier `unsigned char` (InputDefaults.cpp flat_event_map)
    pub const DEFAULT_KEY_MASK: u32 = 0xff;
}

#[cfg(not(target_os = "android"))]
mod codes {
    pub const MAX_KEY: usize = 0o600;
    pub const KEY_UP: u32 = 0o403;
    pub const KEY_DOWN: u32 = 0o402;
    pub const KEY_LEFT: u32 = 0o404;
    pub const KEY_RIGHT: u32 = 0o405;
    pub const KEY_RETURN: u32 = 10;
    pub const KEY_F1: u32 = 0o411;
    pub const KEY_F2: u32 = 0o412;
    pub const KEY_F3: u32 = 0o413;
    pub const KEY_F4: u32 = 0o414;
    pub const KEY_F5: u32 = 0o415;
    pub const KEY_F6: u32 = 0o416;
    pub const KEY_F7: u32 = 0o417;
    pub const KEY_F8: u32 = 0o420;
    pub const KEY_F9: u32 = 0o421;
    pub const KEY_F10: u32 = 0o422;
    pub const KEY_F11: u32 = 0o423;
    pub const KEY_F12: u32 = 0o424;
    pub const KEY_ESCAPE: u32 = 0x1b;
    pub const KEY_TAB: u32 = 9;
    /// KEY_MENU hat im Original keinen Wert: es folgt auf KEY_BACK (0o407)
    pub const KEY_MENU: u32 = 0o410;
    /// KEY_APP1.. folgen auf KEY_MENU
    pub const KEY_APP1: u32 = 0o411;
    pub const KEY_APP2: u32 = 0o412;
    pub const KEY_APP3: u32 = 0o413;
    pub const KEY_APP4: u32 = 0o414;
    pub const KEY_APP5: u32 = 0o415;
    pub const KEY_APP6: u32 = 0o416;
    /// Schlüssel der Standardtabelle sind hier `uint16_t` (USE_POLL_EVENT)
    pub const DEFAULT_KEY_MASK: u32 = 0xffff;
}

pub use codes::*;

/// ParseKeyCode(): Tastenname -> Code (0 = ungültig)
pub fn parse_key_code(data: &[u8]) -> u32 {
    let names = key_names();
    for (name, key) in names {
        if data == name.as_bytes() {
            return key;
        }
    }
    if data.len() == 1 { data[0].to_ascii_uppercase() as u32 } else { 0 }
}

#[cfg(target_os = "android")]
fn key_names() -> Vec<(&'static str, u32)> {
    let mut v = common_names();
    v.splice(18..18, [
        ("BUTTON_R1", KEYCODE_BUTTON_R1), ("BUTTON_R2", KEYCODE_BUTTON_R2), ("BUTTON_L1", KEYCODE_BUTTON_L1),
        ("BUTTON_L2", KEYCODE_BUTTON_L2), ("BUTTON_A", KEYCODE_BUTTON_A), ("BUTTON_B", KEYCODE_BUTTON_B),
        ("BUTTON_C", KEYCODE_BUTTON_C), ("BUTTON_X", KEYCODE_BUTTON_X), ("BUTTON_Y", KEYCODE_BUTTON_Y),
        ("BUTTON_Z", KEYCODE_BUTTON_Z), ("MEDIA_NEXT", KEYCODE_MEDIA_NEXT), ("MEDIA_PREVIOUS", KEYCODE_MEDIA_PREVIOUS),
        ("MEDIA_PLAY_PAUSE", KEYCODE_MEDIA_PLAY_PAUSE), ("VOLUME_UP", KEY_VOLUME_UP), ("VOLUME_DOWN", KEY_VOLUME_DOWN),
    ]);
    v
}

#[cfg(not(target_os = "android"))]
fn key_names() -> Vec<(&'static str, u32)> {
    common_names()
}

/// Gemeinsamer Teil der Tabelle string_to_key (Reihenfolge wie im Original)
fn common_names() -> Vec<(&'static str, u32)> {
    vec![
        ("APP1", KEY_APP1), ("APP2", KEY_APP2), ("APP3", KEY_APP3), ("APP4", KEY_APP4), ("APP5", KEY_APP5), ("APP6", KEY_APP6),
        ("F1", KEY_F1), ("F2", KEY_F2), ("F3", KEY_F3), ("F4", KEY_F4), ("F5", KEY_F5), ("F6", KEY_F6),
        ("F7", KEY_F7), ("F8", KEY_F8), ("F9", KEY_F9), ("F10", KEY_F10), ("F11", KEY_F11), ("F12", KEY_F12),
        ("LEFT", KEY_LEFT), ("RIGHT", KEY_RIGHT), ("UP", KEY_UP), ("DOWN", KEY_DOWN),
        ("RETURN", KEY_RETURN), ("ESCAPE", KEY_ESCAPE), ("MENU", KEY_MENU), ("TAB", KEY_TAB),
    ]
}
