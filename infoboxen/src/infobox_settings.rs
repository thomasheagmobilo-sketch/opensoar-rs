// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! InfoBoxes/InfoBoxSettings.cpp: Standardbelegung der InfoBox-Panels.
//! Die Zahlen der InfoBox-Typen (`InfoBoxFactory::Type`) stehen als Konstanten hier, gemessen am Referenztreiber.

pub const MAX_PANELS: usize = 8;
pub const PREASSIGNED_PANELS: usize = 3;
pub const MAX_CONTENTS: usize = 24;
/// Größe von `StaticString<32>`: höchstens 31 Zeichen
pub const NAME_CAPACITY: usize = 32;

/// `InfoBoxFactory::Type` (nur die in den Standardpanels benutzten Einträge)
pub mod ty {
    pub const E_HEIGHT_AGL: u8 = 1;
    pub const E_THERMAL_30S: u8 = 2;
    pub const E_GR_CRUISE: u8 = 5;
    pub const E_SPEED_GPS: u8 = 6;
    pub const E_TL_AVG: u8 = 7;
    pub const E_TL_GAIN: u8 = 8;
    pub const E_TL_TIME: u8 = 9;
    pub const E_MAC_CREADY: u8 = 10;
    pub const E_WP_DISTANCE: u8 = 11;
    pub const E_WP_NAME: u8 = 14;
    pub const E_FIN_DISTANCE: u8 = 18;
    pub const E_TRACK_GPS: u8 = 23;
    pub const E_VERTICAL_SPEED_GPS: u8 = 24;
    pub const E_TIME_SINCE_TAKEOFF: u8 = 36;
    pub const E_TIME_LOCAL: u8 = 39;
    pub const E_FIN_TIME: u8 = 41;
    pub const E_WP_TIME: u8 = 42;
    pub const E_FIN_TIME_LOCAL: u8 = 45;
    pub const E_CC_SPEED: u8 = 61;
    pub const E_FIN_GR: u8 = 66;
    pub const E_ALTERNATE_1_GR: u8 = 69;
    pub const E_GR_AVG: u8 = 71;
    pub const E_NAV_ALTITUDE: u8 = 94;
    pub const E_FIN_ALT_DIFF: u8 = 15;
}

/// `InfoBoxSettings::Geometry::SPLIT_8`
pub const GEOMETRY_SPLIT_8: u8 = 0;
/// `InfoBoxSettings::BorderStyle::CARD`
pub const BORDER_STYLE_CARD: u8 = 4;

/// `StaticString<32>` mit Kürzung auf 31 Byte beim Zuweisen
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PanelName(String);

impl PanelName {
    pub fn set(&mut self, s: &str) {
        let mut end = s.len().min(NAME_CAPACITY - 1);
        while !s.is_char_boundary(end) {
            end -= 1;
        }
        self.0 = s[..end].to_string();
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// `InfoBoxSettings::Panel`
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Panel {
    pub name: PanelName,
    pub contents: [u8; MAX_CONTENTS],
}

impl Panel {
    /// `Panel::Clear()` (`MIN_TYPE_VAL` ist 0)
    pub fn clear(&mut self) {
        self.name.clear();
        self.contents = [0; MAX_CONTENTS];
    }

    /// `Panel::IsEmpty()`
    pub fn is_empty(&self) -> bool {
        self.contents.iter().all(|&c| c == 0)
    }
}

/// `InfoBoxSettings` (nur die Felder mit Standardwerten)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InfoBoxSettings {
    pub use_final_glide: bool,
    pub geometry: u8,
    pub scale_title_font: u32,
    pub use_colors: bool,
    pub border_style: u8,
    pub card_sparkline: bool,
    pub panels: [Panel; MAX_PANELS],
}

impl InfoBoxSettings {
    /// `InfoBoxSettings::SetDefaults()`
    pub fn new() -> Self {
        let mut s = Self {
            use_final_glide: false,
            geometry: 0,
            scale_title_font: 0,
            use_colors: false,
            border_style: 0,
            card_sparkline: false,
            panels: Default::default(),
        };
        s.set_defaults();
        s
    }

    pub fn set_defaults(&mut self) {
        use ty::*;
        self.use_final_glide = false;
        self.geometry = GEOMETRY_SPLIT_8;
        self.scale_title_font = 100;
        self.use_colors = true;
        self.border_style = BORDER_STYLE_CARD;
        self.card_sparkline = true;
        for p in &mut self.panels {
            p.clear();
        }
        const DFLT_CONFIG_BOXES: usize = 9;
        const DFLT_CONFIG_PANELS: usize = 4;
        const CONTENTS: [[u8; DFLT_CONFIG_BOXES]; DFLT_CONFIG_PANELS] = [
            [E_WP_DISTANCE, E_TL_AVG, E_NAV_ALTITUDE, E_HEIGHT_AGL, E_TL_GAIN, E_MAC_CREADY, E_TL_TIME, E_THERMAL_30S, E_TIME_LOCAL],
            [E_WP_DISTANCE, E_ALTERNATE_1_GR, E_NAV_ALTITUDE, E_HEIGHT_AGL, E_VERTICAL_SPEED_GPS, E_MAC_CREADY, E_SPEED_GPS, E_TRACK_GPS, E_GR_CRUISE],
            [E_WP_DISTANCE, E_ALTERNATE_1_GR, E_NAV_ALTITUDE, E_HEIGHT_AGL, E_FIN_ALT_DIFF, E_MAC_CREADY, E_FIN_GR, E_GR_AVG, E_FIN_TIME],
            [E_WP_NAME, E_FIN_TIME_LOCAL, E_WP_DISTANCE, E_WP_TIME, E_FIN_DISTANCE, E_FIN_TIME, E_TIME_LOCAL, E_TIME_SINCE_TAKEOFF, E_CC_SPEED],
        ];
        self.panels[0].name.set("Circling");
        self.panels[1].name.set("Cruise");
        self.panels[2].name.set("FinalGlide");
        for i in PREASSIGNED_PANELS..MAX_PANELS {
            self.panels[i].name.set(&format!("AUX-{}", i - 2));
        }
        for (i, row) in CONTENTS.iter().enumerate() {
            self.panels[i].contents[..DFLT_CONFIG_BOXES].copy_from_slice(row);
        }
    }
}

impl Default for InfoBoxSettings {
    fn default() -> Self {
        Self::new()
    }
}
