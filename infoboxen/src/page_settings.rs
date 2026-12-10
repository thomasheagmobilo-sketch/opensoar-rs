// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! PageSettings.cpp: Seitenlayouts, Standardwerte, Zusammenschieben, Seitentitel.
//! `gettext` ist hier die Identität (keine Übersetzung geladen), wie im Referenztreiber.

use crate::infobox_settings::{InfoBoxSettings, MAX_PANELS};

/// `PageLayout::Main`
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Main {
    Map = 0,
    FlarmRadar = 1,
    ThermalAssistant = 2,
    Horizon = 3,
}

impl Main {
    /// Nur gültige Werte (`MAX` ist in C++ unerreichbar und wird nicht abgebildet).
    pub fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::Map,
            1 => Self::FlarmRadar,
            2 => Self::ThermalAssistant,
            3 => Self::Horizon,
            _ => panic!("PageLayout::Main außerhalb des Wertebereichs"),
        }
    }
}

/// `PageLayout::Bottom`
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Bottom {
    Nothing = 0,
    CrossSection = 1,
    Custom = 2,
}

impl Bottom {
    pub fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::Nothing,
            1 => Self::CrossSection,
            2 => Self::Custom,
            _ => panic!("PageLayout::Bottom außerhalb des Wertebereichs"),
        }
    }
}

/// `PageLayout::InfoBoxConfig`
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InfoBoxConfig {
    pub enabled: bool,
    pub auto_switch: bool,
    pub panel: u32,
}

impl InfoBoxConfig {
    /// Der Konstruktor `InfoBoxConfig(auto_switch, panel)` schaltet die InfoBoxen immer an.
    pub const fn new(auto_switch: bool, panel: u32) -> Self {
        Self { enabled: true, auto_switch, panel }
    }
}

/// `PageLayout`
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PageLayout {
    pub valid: bool,
    pub main: Main,
    pub infobox_config: InfoBoxConfig,
    pub bottom: Bottom,
}

impl PageLayout {
    const fn with(valid: bool, infobox_config: InfoBoxConfig) -> Self {
        Self { valid, main: Main::Map, infobox_config, bottom: Bottom::Nothing }
    }

    /// `PageLayout::Undefined()`
    pub const fn undefined() -> Self {
        Self::with(false, InfoBoxConfig::new(false, 0))
    }

    /// `PageLayout::Default()`
    pub const fn default_page() -> Self {
        Self::with(true, InfoBoxConfig::new(true, 0))
    }

    /// `PageLayout::Aux()`
    pub const fn aux() -> Self {
        Self::with(true, InfoBoxConfig::new(false, 3))
    }

    /// `PageLayout::FullScreen()`
    pub const fn full_screen() -> Self {
        let mut pl = Self::default_page();
        pl.infobox_config.enabled = false;
        pl
    }

    pub const fn is_defined(&self) -> bool {
        self.valid
    }

    pub fn set_undefined(&mut self) {
        self.valid = false;
    }

    /// `PageLayout::MakeTitle()`. `buffer_size` ist die Größe des Zielpuffers in Byte
    /// (einschließlich der abschließenden Null). Wie in C++ bricht ein Überlauf das
    /// Anhängen ab und liefert, was bis dahin im Puffer steht.
    pub fn make_title(&self, ib: &InfoBoxSettings, buffer_size: usize, concise: bool) -> String {
        if !self.valid {
            return "---".to_string();
        }
        match self.main {
            Main::Map => {}
            Main::FlarmRadar => return "FLARM radar".to_string(),
            Main::ThermalAssistant => return "Thermal assistant".to_string(),
            Main::Horizon => return "Horizon".to_string(),
        }
        let mut b = Builder::new(buffer_size);
        let _ = self.build_title(ib, &mut b, concise);
        b.into_string()
    }

    fn build_title(&self, ib: &InfoBoxSettings, b: &mut Builder, concise: bool) -> Result<(), Overflow> {
        if self.infobox_config.enabled {
            b.append(if concise { "Info" } else { "Map and InfoBoxes" })?;
            if !self.infobox_config.auto_switch && (self.infobox_config.panel as usize) < MAX_PANELS {
                b.append(" ")?;
                b.append(ib.panels[self.infobox_config.panel as usize].name.as_str())?;
            } else if concise {
                b.append(" ")?;
                b.append("Auto")?;
            } else {
                b.append(" (")?;
                b.append("Auto")?;
                b.append(")")?;
            }
        } else if concise {
            b.append("Info Hide")?;
        } else {
            b.append("Map (Full screen)")?;
        }
        match self.bottom {
            Bottom::Nothing | Bottom::Custom => {}
            Bottom::CrossSection => b.append(", XS")?,
        }
        Ok(())
    }
}

struct Overflow;

/// `BasicStringBuilder<char>`: `CanAppend(n)` gilt nur, wenn danach noch Platz für die Null bleibt.
struct Builder {
    buf: Vec<u8>,
    size: usize,
}

impl Builder {
    fn new(size: usize) -> Self {
        Self { buf: Vec::new(), size }
    }

    fn append(&mut self, s: &str) -> Result<(), Overflow> {
        if self.buf.len() + s.len() >= self.size {
            return Err(Overflow);
        }
        self.buf.extend_from_slice(s.as_bytes());
        Ok(())
    }

    fn into_string(self) -> String {
        String::from_utf8_lossy(&self.buf).into_owned()
    }
}

/// `PageSettings`
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PageSettings {
    pub pages: [PageLayout; PageSettings::MAX_PAGES],
    pub n_pages: u32,
    pub distinct_zoom: bool,
}

impl PageSettings {
    pub const MAX_PAGES: usize = 8;

    pub const fn new() -> Self {
        let mut s = Self {
            pages: [PageLayout::undefined(); Self::MAX_PAGES],
            n_pages: 0,
            distinct_zoom: false,
        };
        s.set_defaults();
        s
    }

    /// `PageSettings::SetDefaults()`
    pub const fn set_defaults(&mut self) {
        self.pages[0] = PageLayout::default_page();
        self.pages[1] = PageLayout::full_screen();
        let mut i = 2;
        while i < Self::MAX_PAGES {
            self.pages[i] = PageLayout::undefined();
            i += 1;
        }
        self.n_pages = 2;
        self.distinct_zoom = true;
    }

    /// `PageSettings::Compress()`: nicht definierte Seiten entfernen, Rest mit `Undefined()` füllen.
    pub fn compress(&mut self) {
        let mut last = 0;
        for i in 0..Self::MAX_PAGES {
            if self.pages[i].is_defined() {
                self.pages[last] = self.pages[i];
                last += 1;
            }
        }
        for p in &mut self.pages[last..] {
            *p = PageLayout::undefined();
        }
        self.n_pages = last as u32;
    }
}

impl Default for PageSettings {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn voreinstellung() {
        let s = PageSettings::new();
        assert_eq!(s.n_pages, 2);
        assert!(s.distinct_zoom);
        assert_eq!(s.pages[0], PageLayout::default_page());
        assert!(!s.pages[1].infobox_config.enabled);
        assert!(s.pages[1].valid);
        assert!(!s.pages[2].valid);
        assert_eq!(PageLayout::aux().infobox_config.panel, 3);
        assert!(!PageLayout::aux().infobox_config.auto_switch);
    }

    #[test]
    fn zusammenschieben() {
        let mut s = PageSettings::new();
        s.pages[0] = PageLayout::undefined();
        s.pages[4] = PageLayout::aux();
        s.pages[7] = PageLayout::full_screen();
        s.compress();
        assert_eq!(s.n_pages, 3);
        assert_eq!(s.pages[0], PageLayout::full_screen());
        assert_eq!(s.pages[1], PageLayout::aux());
        assert_eq!(s.pages[2], PageLayout::full_screen());
        assert!(s.pages[3..].iter().all(|p| !p.valid));
    }

    #[test]
    fn titel() {
        let ib = InfoBoxSettings::new();
        let mut l = PageLayout::default_page();
        assert_eq!(l.make_title(&ib, 64, false), "Map and InfoBoxes (Auto)");
        assert_eq!(l.make_title(&ib, 64, true), "Info Auto");
        l.bottom = Bottom::CrossSection;
        assert_eq!(l.make_title(&ib, 64, true), "Info Auto, XS");
        // Überlauf: bis 24 Byte Platz für 23 Zeichen + Null, "Map and InfoBoxes" hat 17, " (" 2 -> 19, "Auto" -> 23 passt nicht in 23
        l.bottom = Bottom::Nothing;
        assert_eq!(l.make_title(&ib, 23, false), "Map and InfoBoxes (");
        assert_eq!(l.make_title(&ib, 0, false), "");
        assert_eq!(PageLayout::full_screen().make_title(&ib, 64, true), "Info Hide");
        assert_eq!(PageLayout::full_screen().make_title(&ib, 64, false), "Map (Full screen)");
        assert_eq!(PageLayout::undefined().make_title(&ib, 64, false), "---");
        let mut r = PageLayout::default_page();
        r.main = Main::Horizon;
        assert_eq!(r.make_title(&ib, 1, false), "Horizon");
        let a = PageLayout::aux();
        assert!(a.make_title(&ib, 64, true).starts_with("Info "));
        let mut off = PageLayout::aux();
        off.infobox_config.panel = 8;
        assert_eq!(off.make_title(&ib, 64, true), "Info Auto");
    }
}
