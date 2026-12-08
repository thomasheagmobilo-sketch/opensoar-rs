// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Gemeinsamer Teil der Rust-Treiber zu vergleich/drv_k26_settings.cpp (drei Plattform-Varianten).
use infoboxen::infobox_settings::{InfoBoxSettings, MAX_PANELS};
use infoboxen::map_settings::MapSettings;
use infoboxen::page_settings::{Bottom, Main, PageLayout, PageSettings};
use infoboxen::ui_settings::{NUMDEV, Platform, SystemSettings, UiSettings};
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

struct Out(String);

impl Out {
    fn k(&mut self, k: &str, v: i64) {
        self.0.push_str(&format!(" {k}={v}"));
    }
    fn b(&mut self, k: &str, v: bool) {
        self.k(k, i64::from(v));
    }
    fn d(&mut self, k: &str, v: f64) {
        self.0.push_str(&format!(" {k}={}", g17(v)));
    }
    fn s(&mut self, k: &str, v: &str) {
        self.0.push_str(&format!(" {k}=\"{v}\""));
    }
    fn raw(&mut self, k: &str, v: &str) {
        self.0.push_str(&format!(" {k}={v}"));
    }
}

fn layout_str(l: &PageLayout) -> String {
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

fn dump_map(o: &mut Out, m: &MapSettings) {
    o.b("circle_zoom_enabled", m.circle_zoom_enabled);
    o.d("max_auto_zoom_distance", m.max_auto_zoom_distance);
    o.b("topography_enabled", m.topography_enabled);
    o.b("enable", m.terrain.enable);
    o.k("slope_shading", m.terrain.slope_shading as i64);
    o.k("contrast", i64::from(m.terrain.contrast));
    o.k("brightness", i64::from(m.terrain.brightness));
    o.k("ramp", i64::from(m.terrain.ramp));
    o.k("contours", m.terrain.contours as i64);
    o.k("aircraft_symbol", i64::from(m.aircraft_symbol));
    o.b("detour_cost_markers_enabled", m.detour_cost_markers_enabled);
    o.k("display_ground_track", i64::from(m.display_ground_track));
    o.b("auto_zoom_enabled", m.auto_zoom_enabled);
    o.k("wind_arrow_style", i64::from(m.wind_arrow_style));
    let w = &m.waypoint;
    o.k("display_text_type", i64::from(w.display_text_type));
    o.k("arrival_height_display", i64::from(w.arrival_height_display));
    o.k("label_selection", i64::from(w.label_selection));
    o.k("landable_render_mode", i64::from(w.landable_render_mode));
    o.k("landable_style", i64::from(w.landable_style));
    o.b("vector_landable_rendering", w.vector_landable_rendering);
    o.b("scale_runway_length", w.scale_runway_length);
    o.k("landable_rendering_scale", i64::from(w.landable_rendering_scale));
    o.b("show_outlanding", w.show_outlanding);
    let a = &m.airspace;
    o.b("enable", a.enable);
    o.b("black_outline", a.renderer.black_outline);
    o.k("altitude_mode", i64::from(a.altitude_mode));
    o.k("clip_altitude", i64::from(a.clip_altitude));
    o.k("fill_mode", i64::from(a.fill_mode));
    o.k("label_selection", i64::from(a.label_selection));
    o.k("airspace_classes", a.renderer.classes.len() as i64);
    for (i, c) in a.renderer.classes.iter().enumerate() {
        o.raw(
            &format!("ac{i}"),
            &format!(
                "{},{}/{}/{},{}/{}/{},{},{}",
                i32::from(c.display),
                c.border_color.r,
                c.border_color.g,
                c.border_color.b,
                c.fill_color.r,
                c.fill_color.g,
                c.fill_color.b,
                c.border_width,
                c.fill_mode as u8
            ),
        );
    }
    o.k("glider_screen_position", i64::from(m.glider_screen_position));
    o.k("cruise_orientation", i64::from(m.cruise_orientation));
    o.k("circling_orientation", i64::from(m.circling_orientation));
    o.d("cruise_scale", m.cruise_scale);
    o.d("circling_scale", m.circling_scale);
    o.k("map_shift_bias", i64::from(m.map_shift_bias));
    o.b("show_flarm_on_map", m.show_flarm_on_map);
    o.b("show_flarm_alarm_level", m.show_flarm_alarm_level);
    o.b("fade_traffic", m.fade_traffic);
    o.b("show_thermal_profile", m.show_thermal_profile);
    o.b("final_glide_bar_mc0_enabled", m.final_glide_bar_mc0_enabled);
    o.k("final_glide_bar_display_mode", i64::from(m.final_glide_bar_display_mode));
    o.b("vario_bar_enabled", m.vario_bar_enabled);
    o.b("show_fai_triangle_areas", m.show_fai_triangle_areas);
    o.k("skylines_traffic_map_mode", i64::from(m.skylines_traffic_map_mode));
    o.b("wind_drift_enabled", m.trail.wind_drift_enabled);
    o.b("scaling_enabled", m.trail.scaling_enabled);
    o.k("type", i64::from(m.trail.ty));
    o.k("length", i64::from(m.trail.length));
    o.b("add_location", m.item_list.add_location);
    o.b("add_arrival_altitude", m.item_list.add_arrival_altitude);
    o.b("show_95_percent_rule_helpers", m.show_95_percent_rule_helpers);
}

fn dump_pages(o: &mut Out, p: &PageSettings) {
    for (i, l) in p.pages.iter().enumerate() {
        o.raw(&format!("pg{i}"), &layout_str(l));
    }
    o.k("n_pages", i64::from(p.n_pages));
    o.b("distinct_zoom", p.distinct_zoom);
}

fn dump_ib(o: &mut Out, s: &InfoBoxSettings) {
    o.b("use_final_glide", s.use_final_glide);
    o.k("geometry", i64::from(s.geometry));
    o.k("scale_title_font", i64::from(s.scale_title_font));
    o.b("use_colors", s.use_colors);
    o.k("border_style", i64::from(s.border_style));
    o.b("card_sparkline", s.card_sparkline);
    for (i, p) in s.panels.iter().enumerate() {
        o.s(&format!("pn{i}"), p.name.as_str());
        let c: Vec<String> = p.contents.iter().map(|v| v.to_string()).collect();
        o.raw(&format!("pn{i}c"), &c.join(","));
        o.b("empty", p.is_empty());
    }
}

fn dump_ui(o: &mut Out, u: &UiSettings) {
    o.k("orientation", i64::from(u.display.orientation));
    o.k("cursor_size", i64::from(u.display.cursor_size));
    o.b("invert_cursor_colors", u.display.invert_cursor_colors);
    o.b("full_screen", u.display.full_screen);
    o.k("menu_timeout", i64::from(u.menu_timeout));
    o.k("scale", i64::from(u.scale));
    o.k("custom_dpi", i64::from(u.custom_dpi));
    o.k("thermal_assistant_position", i64::from(u.thermal_assistant_position));
    o.b("enable_airspace_warning_dialog", u.enable_airspace_warning_dialog);
    o.b("show_menu_button", u.show_menu_button);
    o.b("show_zoom_button", u.show_zoom_button);
    o.k("popup_message_position", i64::from(u.popup_message_position));
    o.k("haptic_feedback", i64::from(u.haptic_feedback));
    o.k("dark_mode", i64::from(u.dark_mode));
    o.k("menu_accent", i64::from(u.menu_accent));
    o.k("coordinate_format", i64::from(u.format.coordinate_format));
    let n = &u.format.units;
    o.k("distance", n.distance_unit as i64);
    o.k("altitude", n.altitude_unit as i64);
    o.k("temperature", n.temperature_unit as i64);
    o.k("speed", n.speed_unit as i64);
    o.k("vspeed", n.vertical_speed_unit as i64);
    o.k("wind", n.wind_speed_unit as i64);
    o.k("task", n.task_speed_unit as i64);
    o.k("pressure", n.pressure_unit as i64);
    o.k("wingload", n.wing_loading_unit as i64);
    o.k("mass", n.mass_unit as i64);
    o.k("rotation", n.rotation_unit as i64);
    dump_map(o, &u.map);
    dump_ib(o, &u.info_boxes);
    let v = &u.vario;
    o.b("show_average", v.show_average);
    o.b("show_mc", v.show_mc);
    o.b("show_speed_to_fly", v.show_speed_to_fly);
    o.b("show_ballast", v.show_ballast);
    o.b("show_bugs", v.show_bugs);
    o.b("show_gross", v.show_gross);
    o.b("show_average_needle", v.show_average_needle);
    o.b("show_thermal_average_needle", v.show_thermal_average_needle);
    let t = &u.traffic;
    o.b("enable_gauge", t.enable_gauge);
    o.b("auto_close_dialog", t.auto_close_dialog);
    o.b("auto_zoom", t.auto_zoom);
    o.b("north_up", t.north_up);
    o.k("radar_zoom", i64::from(t.radar_zoom));
    o.k("gauge_location", i64::from(t.gauge_location));
    dump_pages(o, &u.pages);
    o.k("text_input_style", i64::from(u.dialog.text_input_style));
    o.k("tab_style", i64::from(u.dialog.tab_style));
    o.b("expert", u.dialog.expert);
    o.b("xcsoar_style", u.dialog.xcsoar_style);
    let s = &u.sound;
    o.b("sound_task_enabled", s.sound_task_enabled);
    o.b("sound_modes_enabled", s.sound_modes_enabled);
    o.k("sound_deadband", i64::from(s.sound_deadband));
    o.k("master_volume", i64::from(s.master_volume));
    o.b("enabled", s.vario.enabled);
    o.k("volume", i64::from(s.vario.volume));
    o.b("dead_band_enabled", s.vario.dead_band_enabled);
    o.k("min_frequency", i64::from(s.vario.min_frequency));
    o.k("zero_frequency", i64::from(s.vario.zero_frequency));
    o.k("max_frequency", i64::from(s.vario.max_frequency));
    o.k("min_period_ms", i64::from(s.vario.min_period_ms));
    o.k("max_period_ms", i64::from(s.vario.max_period_ms));
    o.d("min_dead", s.vario.min_dead);
    o.d("max_dead", s.vario.max_dead);
}

fn dump_sys(o: &mut Out, s: &SystemSettings) {
    for (i, d) in s.devices.iter().enumerate().take(NUMDEV) {
        o.raw(
            &format!("dev{i}"),
            &format!(
                "{},{},{},{},{},{},{},{},{},{},{},{},[{}],[{}],[{}],[{}]",
                d.port_type,
                d.baud_rate,
                d.bulk_baud_rate,
                d.tcp_port,
                d.i2c_bus,
                d.i2c_addr,
                d.press_use,
                i32::from(d.enabled),
                i32::from(d.sync_from_device),
                i32::from(d.sync_to_device),
                i32::from(d.k6bt),
                d.engine_type,
                d.path,
                d.port_name,
                d.bluetooth_mac,
                d.driver_name
            ),
        );
    }
}

const NAMES: [&str; 7] =
    ["", "Circling", "ABCDEFGHIJKLMNOPQRSTUVWXYZabcde", "x", "Aufwind-Seite mit Umlauten", "0123456789012345678901234567890", "0123456789012345678901234567890123456789"];

pub fn run(platform: Platform) {
    let stdin = std::io::stdin();
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let t: Vec<&str> = line.split_whitespace().collect();
        if t.is_empty() {
            continue;
        }
        let mut o = Out(String::new());
        match t[0] {
            "D" => {
                // Das Bytemuster der C++-Seite ist wirkungslos, weil jedes ausgegebene Feld gesetzt wird.
                let u = UiSettings::defaults(platform);
                let s = SystemSettings::defaults(platform);
                dump_ui(&mut o, &u);
                dump_sys(&mut o, &s);
                o.b("platform_internal", platform.android_or_apple);
            }
            "T" => {
                let n: Vec<i64> = t[1..10].iter().map(|x| x.parse().unwrap()).collect();
                let mut l = PageLayout::undefined();
                l.valid = n[0] != 0;
                l.main = Main::from_u8(n[1] as u8);
                l.infobox_config.enabled = n[2] != 0;
                l.infobox_config.auto_switch = n[3] != 0;
                l.infobox_config.panel = n[4] as u32;
                l.bottom = Bottom::from_u8(n[5] as u8);
                let mut ib = InfoBoxSettings::new();
                for i in 0..MAX_PANELS {
                    ib.panels[i].name.set(NAMES[(i + n[8] as usize) % 7]);
                }
                let r = l.make_title(&ib, n[7] as usize, n[6] != 0);
                // C++: "buf:" liefert den Puffer, "const:" ein festes Literal; hier genügt die Unterscheidung am Text
                let literal = !l.valid || (l.main != Main::Map);
                o.0.push_str(if literal { "const:" } else { "buf:" });
                o.0.push_str(&r);
            }
            "C" => {
                let mut p = PageSettings::new();
                p.distinct_zoom = false; // C++ legt die Struktur mit Nullen an
                for i in 0..8 {
                    let v: i64 = t[1 + i].parse().unwrap();
                    p.pages[i] = if v != 0 { PageLayout::aux() } else { PageLayout::undefined() };
                    if v == 2 {
                        p.pages[i].main = Main::Horizon;
                    }
                    if v == 3 {
                        p.pages[i].bottom = Bottom::CrossSection;
                    }
                    p.pages[i].infobox_config.panel = i as u32;
                }
                p.n_pages = 99;
                p.compress();
                dump_pages(&mut o, &p);
            }
            _ => {
                writeln!(out, "FEHLER Op {}", t[0]).unwrap();
                return;
            }
        }
        let s = o.0.strip_prefix(' ').unwrap_or(&o.0);
        writeln!(out, "{s}").unwrap();
    }
}
