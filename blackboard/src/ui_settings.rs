// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Der von den Blackboards benutzte Ausschnitt von `UISettings` (UISettings.hpp). Die übrigen Teile
//! (InfoBox-, Dialog-, Karteneinstellungen ...) gehören nicht zu den Blackboards und liegen in ihren eigenen Crates.

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UiSettings {
    pub menu_timeout_s: u32,
    pub scale: u32,
    pub custom_dpi: u32,
    pub enable_airspace_warning_dialog: bool,
    pub show_menu_button: bool,
    pub show_zoom_button: bool,
}

impl UiSettings {
    /// `constexpr GetPercentScale()`
    pub fn get_percent_scale(&self) -> u32 {
        self.scale
    }
}
