// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k26_pages.cpp (PageState.cpp, PageActions.cpp).
use infoboxen::page_settings::{Bottom, InfoBoxConfig, Main, PageLayout, PageSettings};
use infoboxen::pages::{MapZoom, PageActions, PageHost, PageState, PagesState, UiState};
use std::io::{BufRead, Write};

/// C `%.17g` für endliche Zahlen
fn g17(x: f64) -> String {
    if x == 0.0 {
        return if x.is_sign_negative() { "-0" } else { "0" }.to_string();
    }
    let sign = if x < 0.0 { "-" } else { "" };
    let sci = format!("{:.16e}", x.abs());
    let (mant, exp) = sci.split_once('e').unwrap();
    let exp: i32 = exp.parse().unwrap();
    let mut d: Vec<u8> = mant.bytes().filter(|b| *b != b'.').collect();
    while d.len() > 1 && *d.last().unwrap() == b'0' {
        d.pop();
    }
    let s = |a: usize, b: usize| String::from_utf8(d[a..b].to_vec()).unwrap();
    let body = if !(-4..17).contains(&exp) {
        let frac = s(1, d.len());
        let m = if frac.is_empty() { s(0, 1) } else { format!("{}.{}", s(0, 1), frac) };
        format!("{m}e{}{:02}", if exp < 0 { '-' } else { '+' }, exp.abs())
    } else if exp < 0 {
        format!("0.{}{}", "0".repeat((-exp - 1) as usize), s(0, d.len()))
    } else {
        let n = exp as usize + 1;
        if n >= d.len() { format!("{}{}", s(0, d.len()), "0".repeat(n - d.len())) } else { format!("{}.{}", s(0, n), s(n, d.len())) }
    };
    format!("{sign}{body}")
}

/// Zeichnet die Aufrufe auf, wie die Attrappen des C++-Treibers
struct Rec {
    log: Vec<&'static str>,
    map_active: bool,
}

impl PageHost for Rec {
    fn map_active(&self) -> bool {
        self.map_active
    }
    fn disable_pan(&mut self) {
        self.log.push("DisablePan");
    }
    fn set_full_screen(&mut self, full: bool) {
        self.log.push(if full { "SetFullScreen(1)" } else { "SetFullScreen(0)" });
    }
    fn set_bottom_widget(&mut self, id: Option<&'static str>) {
        self.log.push(match id {
            None => "SetBottomWidget(null)",
            Some("CrossSection") => "SetBottomWidget(CrossSection)",
            Some(_) => "SetBottomWidget(Custom)",
        });
    }
    fn activate_map(&mut self) {
        self.log.push("ActivateMap");
    }
    fn show_traffic_radar(&mut self) {
        self.log.push("ShowTrafficRadar");
    }
    fn show_thermal_assistant(&mut self) {
        self.log.push("ShowThermalAssistant");
    }
    fn show_horizon(&mut self) {
        self.log.push("ShowHorizon");
    }
    fn update_display_mode(&mut self) {
        self.log.push("UpdateDisplayMode");
    }
    fn send_ui_state(&mut self) {
        self.log.push("SendUIState");
    }
    fn restore_map_scale(&mut self) {
        self.log.push("RestoreMapScale");
    }
    fn quick_redraw(&mut self) {
        self.log.push("QuickRedraw");
    }
    fn deferred_restore_page(&mut self) {
        self.log.push("DeferredRestorePage");
    }
}

fn lay(l: &PageLayout) -> String {
    format!(
        "{},{},{},{},{},{}",
        i32::from(l.valid),
        l.main as u8,
        i32::from(l.infobox_config.enabled),
        i32::from(l.infobox_config.auto_switch),
        l.infobox_config.panel,
        l.bottom as u8
    )
}

fn rd<'a>(it: &mut impl Iterator<Item = &'a str>) -> PageLayout {
    let mut n = || -> i64 { it.next().unwrap().parse().unwrap() };
    let (v, m, e, a, pn, b) = (n(), n(), n(), n(), n(), n());
    PageLayout {
        valid: v != 0,
        main: Main::from_u8(m as u8),
        infobox_config: InfoBoxConfig { enabled: e != 0, auto_switch: a != 0, panel: pn as u32 },
        bottom: Bottom::from_u8(b as u8),
    }
}

fn dump_state(out: &mut String, s: &PagesState) {
    out.push_str(&format!("current_index={} special={}", s.current_index, lay(&s.special_page)));
    for (i, p) in s.pages.iter().enumerate() {
        out.push_str(&format!(" ps{i}_c={} ps{i}_k={} ps{i}_a={}", g17(p.cruise_scale), g17(p.circling_scale), i32::from(p.auto_zoom_enabled)));
    }
}

fn main() {
    let stdin = std::io::stdin();
    let mut o = std::io::BufWriter::new(std::io::stdout().lock());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let mut it = line.split_whitespace();
        let Some(op) = it.next() else { continue };
        let mut out = String::new();
        match op {
            "S" => {
                // Bytemuster p in der Sonderseite; PagesState::clear() setzt nur Index, Gültigkeit und Seitenzustände
                let p: u8 = it.next().unwrap().parse().unwrap();
                let pv = p != 0;
                let mut s = PagesState {
                    current_index: u32::from_ne_bytes([p; 4]),
                    special_page: PageLayout {
                        valid: pv,
                        main: Main::from_u8(p),
                        infobox_config: InfoBoxConfig { enabled: pv, auto_switch: pv, panel: u32::from_ne_bytes([p; 4]) },
                        bottom: Bottom::from_u8(p),
                    },
                    pages: [PageState { cruise_scale: f64::from_bits(u64::from_ne_bytes([p; 8])), circling_scale: f64::from_bits(u64::from_ne_bytes([p; 8])), auto_zoom_enabled: pv };
                        PageSettings::MAX_PAGES],
                };
                s.clear();
                dump_state(&mut out, &s);
            }
            "A" => {
                let act = it.next().unwrap();
                let n: u32 = it.next().unwrap().parse().unwrap();
                let dz: i64 = it.next().unwrap().parse().unwrap();
                let active: i64 = it.next().unwrap().parse().unwrap();
                let cur: u32 = it.next().unwrap().parse().unwrap();
                let special = rd(&mut it);
                let mut settings = PageSettings::new();
                settings.n_pages = n;
                settings.distinct_zoom = dz != 0;
                for i in 0..8 {
                    settings.pages[i] = rd(&mut it);
                }
                let mut ps = [PageState { cruise_scale: 0.0, circling_scale: 0.0, auto_zoom_enabled: false }; 8];
                for p in &mut ps {
                    p.cruise_scale = it.next().unwrap().parse().unwrap();
                    p.circling_scale = it.next().unwrap().parse().unwrap();
                    p.auto_zoom_enabled = it.next().unwrap().parse::<i64>().unwrap() != 0;
                }
                let mut map = MapZoom {
                    cruise_scale: it.next().unwrap().parse().unwrap(),
                    circling_scale: it.next().unwrap().parse().unwrap(),
                    auto_zoom_enabled: it.next().unwrap().parse::<i64>().unwrap() != 0,
                };
                let arg = rd(&mut it);
                let mut ui = UiState { pages: PagesState { current_index: cur, special_page: special, pages: ps }, auxiliary_enabled: false, auxiliary_index: 0xFFFF };
                let mut host = Rec { log: Vec::new(), map_active: active != 0 };
                let mut r: Option<String> = None;
                {
                    let mut pa = PageActions { ui_state: &mut ui, settings: &settings, map: &mut map, host: &mut host };
                    match act {
                        "next" => pa.next(),
                        "prev" => pa.prev(),
                        "nextindex" => r = Some(format!("r={}", pa.next_index())),
                        "previndex" => r = Some(format!("r={}", pa.prev_index())),
                        "configured" => r = Some(format!("r={}", lay(&pa.configured_layout()))),
                        "current" => r = Some(format!("r={}", lay(&pa.current_layout()))),
                        "update" => pa.update(),
                        "open" => pa.open_layout(&arg),
                        "restore" => pa.restore(),
                        "restorebottom" => pa.restore_bottom(),
                        "showmap" => {
                            pa.show_map();
                            r = Some("r=1".to_string());
                        }
                        "showonlymap" => {
                            pa.show_only_map();
                            r = Some("r=1".to_string());
                        }
                        "radar" => pa.show_traffic_radar(),
                        "thermal" => pa.show_thermal_assistant(),
                        "custom" => pa.set_custom_bottom(),
                        "deferred" => pa.deferred_restore(),
                        _ => {
                            writeln!(o, "FEHLER Aktion {act}").unwrap();
                            return;
                        }
                    }
                }
                // Reihenfolge wie im C++-Treiber: Ergebnis steht vor dem Zustand
                if let Some(r) = r {
                    out.push_str(&r);
                    out.push(' ');
                }
                dump_state(&mut out, &ui.pages);
                out.push_str(&format!(
                    " map_cruise={} map_circling={} map_auto={} aux_en={} aux_idx={} log=[{}]",
                    g17(map.cruise_scale),
                    g17(map.circling_scale),
                    i32::from(map.auto_zoom_enabled),
                    i32::from(ui.auxiliary_enabled),
                    ui.auxiliary_index,
                    host.log.join(",")
                ));
            }
            _ => {
                writeln!(o, "FEHLER Op {op}").unwrap();
                return;
            }
        }
        writeln!(o, "{out}").unwrap();
    }
}
