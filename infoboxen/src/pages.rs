// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! PageState.cpp und PageActions.cpp: reine Seitenlogik (nächste/vorige Seite, Layout-Auswahl,
//! Zoom merken/zurückholen). Die Aufrufe an Fenster und Aktionen laufen über [`PageHost`],
//! damit der Zustand als Eingabe genügt und die Reihenfolge der Aufrufe prüfbar bleibt.

use crate::page_settings::{Bottom, InfoBoxConfig, Main, PageLayout, PageSettings};
use crate::infobox_settings::MAX_PANELS;

/// `PageState`: Zoom-Zustand einer konfigurierten Seite
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PageState {
    pub cruise_scale: f64,
    pub circling_scale: f64,
    pub auto_zoom_enabled: bool,
}

impl PageState {
    /// `PageState::Clear()`
    pub fn clear(&mut self) {
        self.cruise_scale = -1.0;
        self.circling_scale = -1.0;
        self.auto_zoom_enabled = false;
    }
}

/// `PagesState`
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PagesState {
    pub current_index: u32,
    pub special_page: PageLayout,
    pub pages: [PageState; PageSettings::MAX_PAGES],
}

impl PagesState {
    /// `PagesState::Clear()`: setzt den Index, macht die Sonderseite ungültig (die übrigen Felder
    /// der Sonderseite bleiben unverändert) und löscht alle Seitenzustände.
    pub fn clear(&mut self) {
        self.current_index = 0;
        self.special_page.set_undefined();
        for p in &mut self.pages {
            p.clear();
        }
    }
}

/// Der vom UI-Zustand genutzte Teil (`UIState`)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UiState {
    pub pages: PagesState,
    pub auxiliary_enabled: bool,
    pub auxiliary_index: u32,
}

/// Der von den Seitenaktionen benutzte Teil der Karteneinstellungen (`MapSettings`)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MapZoom {
    pub cruise_scale: f64,
    pub circling_scale: f64,
    pub auto_zoom_enabled: bool,
}

/// Aufrufe an Hauptfenster, Karte und Aktionen
pub trait PageHost {
    /// `UIGlobals::GetMapIfActive() != nullptr`
    fn map_active(&self) -> bool;
    fn disable_pan(&mut self);
    fn set_full_screen(&mut self, full: bool);
    /// `Some(kennung)` für ein Widget (`"CrossSection"`, `"Custom"`), `None` für `nullptr`
    fn set_bottom_widget(&mut self, id: Option<&'static str>);
    fn activate_map(&mut self);
    fn show_traffic_radar(&mut self);
    fn show_thermal_assistant(&mut self);
    fn show_horizon(&mut self);
    fn update_display_mode(&mut self);
    fn send_ui_state(&mut self);
    fn restore_map_scale(&mut self);
    fn quick_redraw(&mut self);
    fn deferred_restore_page(&mut self);
}

/// Zustand, Einstellungen und Gegenstelle, auf denen die Seitenaktionen arbeiten
pub struct PageActions<'a, H: PageHost> {
    pub ui_state: &'a mut UiState,
    pub settings: &'a PageSettings,
    pub map: &'a mut MapZoom,
    pub host: &'a mut H,
}

impl<H: PageHost> PageActions<'_, H> {
    /// `LeavePage()`: Zoom der Seite merken
    fn leave_page(&mut self) {
        let state = &mut self.ui_state.pages;
        if state.special_page.is_defined() {
            return;
        }
        if self.host.map_active() {
            let page = &mut state.pages[state.current_index as usize];
            page.cruise_scale = self.map.cruise_scale;
            page.circling_scale = self.map.circling_scale;
            page.auto_zoom_enabled = self.map.auto_zoom_enabled;
        }
    }

    /// `RestoreMapZoom()`
    fn restore_map_zoom(&mut self) {
        let state = &self.ui_state.pages;
        if state.special_page.is_defined() {
            return;
        }
        let page = state.pages[state.current_index as usize];
        if self.settings.distinct_zoom {
            if page.cruise_scale > 0.0 {
                self.map.cruise_scale = page.cruise_scale;
            }
            if page.circling_scale > 0.0 {
                self.map.circling_scale = page.circling_scale;
            }
            self.map.auto_zoom_enabled = page.auto_zoom_enabled;
            if self.host.map_active() {
                self.host.restore_map_scale();
                self.host.quick_redraw();
            }
        }
    }

    /// `GetConfiguredLayout()`
    pub fn configured_layout(&self) -> PageLayout {
        self.settings.pages[self.ui_state.pages.current_index as usize]
    }

    /// `GetCurrentLayout()`
    pub fn current_layout(&self) -> PageLayout {
        let state = &self.ui_state.pages;
        if state.special_page.is_defined() { state.special_page } else { self.configured_layout() }
    }

    /// `Update()`
    pub fn update(&mut self) {
        let l = self.current_layout();
        self.load_layout(&l);
    }

    /// `NextIndex()`; Voraussetzung wie in C++: `n_pages > 0`
    pub fn next_index(&self) -> u32 {
        let state = &self.ui_state.pages;
        if state.special_page.is_defined() {
            // eine Sonderseite verlassen heißt: zurück zur letzten konfigurierten Seite
            return state.current_index;
        }
        state.current_index.wrapping_add(1) % self.settings.n_pages
    }

    /// `Next()`
    pub fn next(&mut self) {
        self.leave_page();
        self.ui_state.pages.current_index = self.next_index();
        self.ui_state.pages.special_page.set_undefined();
        self.update();
        self.restore_map_zoom();
    }

    /// `PrevIndex()`; Voraussetzung wie in C++: `n_pages > 0`
    pub fn prev_index(&self) -> u32 {
        let state = &self.ui_state.pages;
        if state.special_page.is_defined() {
            return state.current_index;
        }
        state.current_index.wrapping_add(self.settings.n_pages).wrapping_sub(1) % self.settings.n_pages
    }

    /// `Prev()`
    pub fn prev(&mut self) {
        self.leave_page();
        self.ui_state.pages.current_index = self.prev_index();
        self.ui_state.pages.special_page.set_undefined();
        self.update();
        self.restore_map_zoom();
    }

    fn load_main(&mut self, main: Main) {
        match main {
            Main::Map => self.host.activate_map(),
            Main::FlarmRadar => self.host.show_traffic_radar(),
            Main::ThermalAssistant => self.host.show_thermal_assistant(),
            Main::Horizon => self.host.show_horizon(),
        }
    }

    fn load_bottom(&mut self, bottom: Bottom) {
        match bottom {
            Bottom::Nothing => self.host.set_bottom_widget(None),
            Bottom::CrossSection => self.host.set_bottom_widget(Some("CrossSection")),
            Bottom::Custom => {} // nicht anfassen
        }
    }

    fn load_info_boxes(&mut self, config: &InfoBoxConfig) {
        if !config.enabled {
            self.host.set_full_screen(true);
            self.ui_state.auxiliary_enabled = false;
        } else if !config.auto_switch && (config.panel as usize) < MAX_PANELS {
            self.host.set_full_screen(false);
            self.ui_state.auxiliary_enabled = true;
            self.ui_state.auxiliary_index = config.panel;
        } else {
            self.host.set_full_screen(false);
            self.ui_state.auxiliary_enabled = false;
        }
    }

    /// `LoadLayout()`: lädt das Layout, ohne die Seitenangabe im UI-Zustand zu ändern
    fn load_layout(&mut self, layout: &PageLayout) {
        if !layout.valid {
            return;
        }
        self.host.disable_pan();
        self.load_info_boxes(&layout.infobox_config);
        self.load_bottom(layout.bottom);
        self.load_main(layout.main);
        self.host.update_display_mode();
        self.host.send_ui_state();
    }

    /// `OpenLayout()`
    pub fn open_layout(&mut self, layout: &PageLayout) {
        self.leave_page();
        self.ui_state.pages.special_page = *layout;
        self.load_layout(layout);
    }

    /// `Restore()`
    pub fn restore(&mut self) {
        if !self.ui_state.pages.special_page.is_defined() {
            return;
        }
        self.ui_state.pages.special_page.set_undefined();
        let l = self.configured_layout();
        self.load_layout(&l);
        self.restore_map_zoom();
    }

    /// `DeferredRestore()`
    pub fn deferred_restore(&mut self) {
        self.host.deferred_restore_page();
    }

    /// `RestoreBottom()`
    pub fn restore_bottom(&mut self) {
        if !self.ui_state.pages.special_page.is_defined() {
            return;
        }
        let configured = self.configured_layout();
        if self.ui_state.pages.special_page.bottom == configured.bottom {
            return;
        }
        self.ui_state.pages.special_page.bottom = configured.bottom;
        if self.ui_state.pages.special_page == configured {
            self.ui_state.pages.special_page.set_undefined();
        }
        self.load_bottom(configured.bottom);
    }

    /// `ShowMap()`
    pub fn show_map(&mut self) {
        let mut layout = self.current_layout();
        if layout.main != Main::Map {
            // die Karte wird gerade nicht gezeigt: aktivieren
            if self.configured_layout().main == Main::Map {
                self.restore();
            } else {
                // Sonderseite auf Basis der aktuellen Seite erzeugen
                layout.main = Main::Map;
                self.open_layout(&layout);
            }
        }
        self.host.activate_map();
    }

    /// `ShowOnlyMap()`
    pub fn show_only_map(&mut self) {
        self.open_layout(&PageLayout::full_screen());
        self.host.activate_map();
    }

    /// `ShowTrafficRadar()`
    pub fn show_traffic_radar(&mut self) {
        self.show_special(Main::FlarmRadar);
    }

    /// `ShowThermalAssistant()`
    pub fn show_thermal_assistant(&mut self) {
        self.show_special(Main::ThermalAssistant);
    }

    fn show_special(&mut self, main: Main) {
        let mut layout = self.current_layout();
        if layout.main == main {
            return; // wird schon gezeigt
        }
        if self.configured_layout().main == main {
            self.restore();
        } else {
            layout.main = main;
            layout.bottom = Bottom::Nothing;
            self.open_layout(&layout);
        }
    }

    /// `SetCustomBottom()`
    pub fn set_custom_bottom(&mut self) {
        let mut l = self.current_layout();
        l.bottom = Bottom::Custom;
        self.ui_state.pages.special_page = l;
        self.host.set_bottom_widget(Some("Custom"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Rec {
        log: Vec<&'static str>,
        active: bool,
    }

    impl PageHost for Rec {
        fn map_active(&self) -> bool {
            self.active
        }
        fn disable_pan(&mut self) {
            self.log.push("pan");
        }
        fn set_full_screen(&mut self, f: bool) {
            self.log.push(if f { "fs1" } else { "fs0" });
        }
        fn set_bottom_widget(&mut self, id: Option<&'static str>) {
            self.log.push(id.unwrap_or("null"));
        }
        fn activate_map(&mut self) {
            self.log.push("map");
        }
        fn show_traffic_radar(&mut self) {
            self.log.push("radar");
        }
        fn show_thermal_assistant(&mut self) {
            self.log.push("thermal");
        }
        fn show_horizon(&mut self) {
            self.log.push("horizon");
        }
        fn update_display_mode(&mut self) {
            self.log.push("udm");
        }
        fn send_ui_state(&mut self) {
            self.log.push("sui");
        }
        fn restore_map_scale(&mut self) {
            self.log.push("rms");
        }
        fn quick_redraw(&mut self) {
            self.log.push("qr");
        }
        fn deferred_restore_page(&mut self) {
            self.log.push("drp");
        }
    }

    fn zustand() -> (UiState, PageSettings, MapZoom) {
        let mut ps = PagesState {
            current_index: 0,
            special_page: PageLayout::undefined(),
            pages: [PageState { cruise_scale: 0.0, circling_scale: 0.0, auto_zoom_enabled: false }; 8],
        };
        ps.clear();
        let mut s = PageSettings::new();
        s.n_pages = 3;
        s.pages[2] = PageLayout::aux();
        (
            UiState { pages: ps, auxiliary_enabled: false, auxiliary_index: 0xFFFF },
            s,
            MapZoom { cruise_scale: 500.0, circling_scale: 100.0, auto_zoom_enabled: true },
        )
    }

    #[test]
    fn index_umlauf() {
        let (mut u, s, mut m) = zustand();
        let mut h = Rec::default();
        u.pages.current_index = 2;
        let pa = PageActions { ui_state: &mut u, settings: &s, map: &mut m, host: &mut h };
        assert_eq!(pa.next_index(), 0);
        assert_eq!(pa.prev_index(), 1);
        pa.ui_state.pages.current_index = 0;
        assert_eq!(pa.prev_index(), 2);
        pa.ui_state.pages.special_page = PageLayout::aux();
        assert_eq!(pa.next_index(), 0);
        assert_eq!(pa.prev_index(), 0);
    }

    #[test]
    fn weiter_merkt_zoom_und_ruft_der_reihe_nach() {
        let (mut u, s, mut m) = zustand();
        let mut h = Rec { active: true, ..Default::default() };
        PageActions { ui_state: &mut u, settings: &s, map: &mut m, host: &mut h }.next();
        assert_eq!(u.pages.current_index, 1);
        assert_eq!(u.pages.pages[0].cruise_scale, 500.0);
        assert_eq!(u.pages.pages[0].circling_scale, 100.0);
        assert!(u.pages.pages[0].auto_zoom_enabled);
        // Seite 1 ist ohne gemerkten Zoom: Karte behält ihre Maßstäbe, Auto-Zoom wird übernommen (aus)
        assert_eq!(m.cruise_scale, 500.0);
        assert!(!m.auto_zoom_enabled);
        assert_eq!(h.log, ["pan", "fs1", "null", "map", "udm", "sui", "rms", "qr"]);
    }

    #[test]
    fn zoom_nur_mit_distinct_zoom_und_positiv() {
        let (mut u, mut s, mut m) = zustand();
        s.distinct_zoom = false;
        let mut h = Rec { active: true, ..Default::default() };
        u.pages.pages[1].cruise_scale = 42.0;
        PageActions { ui_state: &mut u, settings: &s, map: &mut m, host: &mut h }.next();
        assert_eq!(m.cruise_scale, 500.0);
        assert!(!h.log.contains(&"rms"));
    }

    #[test]
    fn nur_karte_und_sonderseite() {
        let (mut u, s, mut m) = zustand();
        let mut h = Rec::default();
        {
            let mut pa = PageActions { ui_state: &mut u, settings: &s, map: &mut m, host: &mut h };
            pa.show_only_map();
            assert!(pa.ui_state.pages.special_page.is_defined());
            assert!(!pa.current_layout().infobox_config.enabled);
            pa.restore();
            assert!(!pa.ui_state.pages.special_page.is_defined());
        }
        assert_eq!(h.log[h.log.len() - 6..], ["pan", "fs0", "null", "map", "udm", "sui"][..]);
    }

    #[test]
    fn radar_nutzt_konfigurierte_seite_wenn_moeglich() {
        let (mut u, mut s, mut m) = zustand();
        s.pages[0].main = Main::FlarmRadar;
        let mut h = Rec::default();
        let mut pa = PageActions { ui_state: &mut u, settings: &s, map: &mut m, host: &mut h };
        pa.show_traffic_radar();
        assert!(!pa.ui_state.pages.special_page.is_defined());
        pa.show_thermal_assistant();
        assert!(pa.ui_state.pages.special_page.is_defined());
        assert_eq!(pa.current_layout().main, Main::ThermalAssistant);
        assert_eq!(pa.current_layout().bottom, Bottom::Nothing);
        pa.show_traffic_radar();
        assert!(!pa.ui_state.pages.special_page.is_defined());
        assert_eq!(pa.current_layout().main, Main::FlarmRadar);
    }

    #[test]
    fn unterteil_zurueck() {
        let (mut u, s, mut m) = zustand();
        let mut h = Rec::default();
        let mut pa = PageActions { ui_state: &mut u, settings: &s, map: &mut m, host: &mut h };
        pa.set_custom_bottom();
        assert_eq!(pa.ui_state.pages.special_page.bottom, Bottom::Custom);
        pa.restore_bottom();
        // gleiche Seite wie konfiguriert -> Sonderseite wird wieder ungültig
        assert!(!pa.ui_state.pages.special_page.is_defined());
        pa.restore_bottom();
        assert_eq!(h.log, ["Custom", "null"]);
    }

    #[test]
    fn clear_laesst_rest_der_sonderseite() {
        let mut p = PagesState {
            current_index: 5,
            special_page: PageLayout::aux(),
            pages: [PageState { cruise_scale: 1.0, circling_scale: 2.0, auto_zoom_enabled: true }; 8],
        };
        p.clear();
        assert_eq!(p.current_index, 0);
        assert!(!p.special_page.valid);
        assert_eq!(p.special_page.infobox_config.panel, 3);
        assert!(p.pages.iter().all(|x| x.cruise_scale == -1.0 && x.circling_scale == -1.0 && !x.auto_zoom_enabled));
    }

    #[test]
    fn zoom_wird_bei_sonderseite_nicht_zurueckgeholt() {
        let (mut u, s, mut m) = zustand();
        let mut h = Rec { active: true, ..Default::default() };
        u.pages.special_page = PageLayout::aux();
        u.pages.pages[0].cruise_scale = 42.0;
        PageActions { ui_state: &mut u, settings: &s, map: &mut m, host: &mut h }.restore_map_zoom();
        assert_eq!(m.cruise_scale, 500.0);
        assert!(h.log.is_empty());
    }

    #[test]
    fn panel_ausserhalb_ist_automatik() {
        let (mut u, s, mut m) = zustand();
        let mut h = Rec::default();
        let mut l = PageLayout::aux();
        l.infobox_config.panel = 8;
        PageActions { ui_state: &mut u, settings: &s, map: &mut m, host: &mut h }.open_layout(&l);
        assert!(!u.auxiliary_enabled);
        l.infobox_config.panel = 7;
        PageActions { ui_state: &mut u, settings: &s, map: &mut m, host: &mut h }.open_layout(&l);
        assert!(u.auxiliary_enabled);
        assert_eq!(u.auxiliary_index, 7);
    }
}
