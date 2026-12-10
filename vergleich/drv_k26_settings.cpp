// Referenz-Treiber (Welle k26, Modul k26_settings): SetDefaults der UI-/System-/Karten-Einstellungen
// direkt aus dem Original (InfoBoxSettings, PageSettings, DisplaySettings, UISettings, SystemSettings, MapSettings
// samt den von ihnen aufgerufenen kleinen Einstellungen).
// Eingabe: "D p"                  -> Strukturen mit Bytemuster p fuellen, SetDefaults, alle gesetzten Felder ausgeben
//          "T v m e a pn b c n nm" -> PageLayout::MakeTitle (gueltig, Haupt, InfoBoxen an, auto, Panel, unten, kurz, Puffergroesse, Namensnummer)
//          "C v0 v1 .. v7"         -> PageSettings::Compress (Gueltigkeit der 8 Seiten, Rest wie Nummer der Seite)
#include "Language/Language.hpp"
#include "Asset.hpp"
#include <cstdio>
#include <cstring>
#include <iostream>
#include <sstream>
#include <string>
#include "Units/Settings.cpp"
#include "Terrain/TerrainSettings.cpp"
#include "Renderer/AirspaceRendererSettings.cpp"
#include "Gauge/VarioSettings.cpp"
#include "Gauge/TrafficSettings.cpp"
#include "Audio/VarioSettings.cpp"
#include "Audio/Settings.cpp"
#include "Dialogs/DialogSettings.cpp"
#include "DisplaySettings.cpp"
#include "MapSettings.cpp"
#include "InfoBoxes/InfoBoxSettings.cpp"
#include "PageSettings.cpp"
#include "UISettings.cpp"
#include "SystemSettings.cpp"

static std::string out;
static void K(const char *k, long long v) { out += ' '; out += k; out += '='; out += std::to_string(v); }
static void KD(const char *k, double v) { char b[64]; std::snprintf(b, sizeof b, "%.17g", v); out += ' '; out += k; out += '='; out += b; }
static void KS(const char *k, const char *s) { out += ' '; out += k; out += "=\""; out += s; out += '"'; }
#define KN(base, fld) K(#fld, (long long)(base).fld)
#define KB(base, fld) K(#fld, (base).fld ? 1 : 0)

static void dump_units(const UnitSetting &u) {
  K("distance", (int)u.distance_unit); K("altitude", (int)u.altitude_unit); K("temperature", (int)u.temperature_unit);
  K("speed", (int)u.speed_unit); K("vspeed", (int)u.vertical_speed_unit); K("wind", (int)u.wind_speed_unit);
  K("task", (int)u.task_speed_unit); K("pressure", (int)u.pressure_unit); K("wingload", (int)u.wing_loading_unit);
  K("mass", (int)u.mass_unit); K("rotation", (int)u.rotation_unit);
}
static void dump_map(const MapSettings &m) {
  KB(m, circle_zoom_enabled); KD("max_auto_zoom_distance", m.max_auto_zoom_distance); KB(m, topography_enabled);
  KB(m.terrain, enable); KN(m.terrain, slope_shading); KN(m.terrain, contrast); KN(m.terrain, brightness); KN(m.terrain, ramp); KN(m.terrain, contours);
  KN(m, aircraft_symbol); KB(m, detour_cost_markers_enabled); KN(m, display_ground_track); KB(m, auto_zoom_enabled); KN(m, wind_arrow_style);
  KN(m.waypoint, display_text_type); KN(m.waypoint, arrival_height_display); KN(m.waypoint, label_selection); KN(m.waypoint, landable_render_mode);
  KN(m.waypoint, landable_style); KB(m.waypoint, vector_landable_rendering); KB(m.waypoint, scale_runway_length); KN(m.waypoint, landable_rendering_scale); KB(m.waypoint, show_outlanding);
  KB(m.airspace, enable); KB(m.airspace, black_outline); KN(m.airspace, altitude_mode); KN(m.airspace, clip_altitude); KN(m.airspace, fill_mode); KN(m.airspace, label_selection);
  K("airspace_classes", AIRSPACECLASSCOUNT);
  for (unsigned i = 0; i < AIRSPACECLASSCOUNT; i++) {
    const auto &c = m.airspace.classes[i];
    char b[40]; std::snprintf(b, sizeof b, "ac%u", i);
    out += ' '; out += b; out += '=';
    out += std::to_string((int)c.display) + "," + std::to_string(c.border_color.Red()) + "/" + std::to_string(c.border_color.Green()) + "/" + std::to_string(c.border_color.Blue()) + ","
         + std::to_string(c.fill_color.Red()) + "/" + std::to_string(c.fill_color.Green()) + "/" + std::to_string(c.fill_color.Blue()) + "," + std::to_string(c.border_width) + "," + std::to_string((int)c.fill_mode);
  }
  KN(m, glider_screen_position); KN(m, cruise_orientation); KN(m, circling_orientation); KD("cruise_scale", m.cruise_scale); KD("circling_scale", m.circling_scale);
  KN(m, map_shift_bias); KB(m, show_flarm_on_map); KB(m, show_flarm_alarm_level); KB(m, fade_traffic); KB(m, show_thermal_profile);
  KB(m, final_glide_bar_mc0_enabled); KN(m, final_glide_bar_display_mode); KB(m, vario_bar_enabled); KB(m, show_fai_triangle_areas); KN(m, skylines_traffic_map_mode);
  KB(m.trail, wind_drift_enabled); KB(m.trail, scaling_enabled); KN(m.trail, type); KN(m.trail, length);
  KB(m.item_list, add_location); KB(m.item_list, add_arrival_altitude); KB(m, show_95_percent_rule_helpers);
}
static void dump_pages(const PageSettings &p) {
  for (unsigned i = 0; i < PageSettings::MAX_PAGES; i++) {
    const auto &l = p.pages[i]; char b[16]; std::snprintf(b, sizeof b, "pg%u", i);
    out += ' '; out += b; out += '=';
    out += std::to_string((int)l.valid) + "," + std::to_string((int)l.main) + "," + std::to_string((int)l.infobox_config.enabled) + "," + std::to_string((int)l.infobox_config.auto_switch) + ","
         + std::to_string(l.infobox_config.panel) + "," + std::to_string((int)l.bottom);
  }
  KN(p, n_pages); KB(p, distinct_zoom);
}
static void dump_ib(const InfoBoxSettings &s) {
  KB(s, use_final_glide); KN(s, geometry); KN(s, scale_title_font); KB(s, use_colors); KN(s, border_style); KB(s, card_sparkline);
  for (unsigned i = 0; i < InfoBoxSettings::MAX_PANELS; i++) {
    char b[16]; std::snprintf(b, sizeof b, "pn%u", i);
    KS(b, s.panels[i].name.c_str());
    out += ' '; out += b; out += "c=";
    for (unsigned j = 0; j < InfoBoxSettings::Panel::MAX_CONTENTS; j++) { if (j) out += ','; out += std::to_string((int)s.panels[i].contents[j]); }
    K("empty", s.panels[i].IsEmpty() ? 1 : 0);
  }
}
static void dump_sound(const SoundSettings &s) {
  KB(s, sound_task_enabled); KB(s, sound_modes_enabled); KN(s, sound_deadband); KN(s, master_volume);
  KB(s.vario, enabled); KN(s.vario, volume); KB(s.vario, dead_band_enabled); KN(s.vario, min_frequency); KN(s.vario, zero_frequency); KN(s.vario, max_frequency);
  KN(s.vario, min_period_ms); KN(s.vario, max_period_ms); KD("min_dead", s.vario.min_dead); KD("max_dead", s.vario.max_dead);
}
static void dump_ui(const UISettings &u) {
  KN(u.display, orientation); KN(u.display, cursor_size); KB(u.display, invert_cursor_colors); KB(u.display, full_screen);
  K("menu_timeout", (long long)u.menu_timeout.count()); KN(u, scale); KN(u, custom_dpi); KN(u, thermal_assistant_position);
  KB(u, enable_airspace_warning_dialog); KB(u, show_menu_button); KB(u, show_zoom_button); KN(u, popup_message_position); KN(u, haptic_feedback); KN(u, dark_mode); KN(u, menu_accent);
  K("coordinate_format", (int)u.format.coordinate_format); dump_units(u.format.units);
  dump_map(u.map); dump_ib(u.info_boxes);
  KB(u.vario, show_average); KB(u.vario, show_mc); KB(u.vario, show_speed_to_fly); KB(u.vario, show_ballast); KB(u.vario, show_bugs); KB(u.vario, show_gross);
  KB(u.vario, show_average_needle); KB(u.vario, show_thermal_average_needle);
  KB(u.traffic, enable_gauge); KB(u.traffic, auto_close_dialog); KB(u.traffic, auto_zoom); KB(u.traffic, north_up); KN(u.traffic, radar_zoom); KN(u.traffic, gauge_location);
  dump_pages(u.pages);
  KN(u.dialog, text_input_style); KN(u.dialog, tab_style); KB(u.dialog, expert); KB(u.dialog, xcsoar_style);
  dump_sound(u.sound);
}
static void dump_sys(const SystemSettings &s) {
  for (unsigned i = 0; i < NUMDEV; i++) {
    const auto &d = s.devices[i]; char b[16]; std::snprintf(b, sizeof b, "dev%u", i);
    out += ' '; out += b; out += '=';
    out += std::to_string((int)d.port_type) + "," + std::to_string(d.baud_rate) + "," + std::to_string(d.bulk_baud_rate) + "," + std::to_string(d.tcp_port) + "," + std::to_string(d.i2c_bus) + "," + std::to_string(d.i2c_addr) + ","
         + std::to_string((unsigned)d.press_use) + "," + std::to_string((int)d.enabled) + "," + std::to_string((int)d.sync_from_device) + "," + std::to_string((int)d.sync_to_device) + "," + std::to_string((int)d.k6bt) + ","
         + std::to_string((int)d.engine_type) + ",[" + d.path.c_str() + "],[" + d.port_name.c_str() + "],[" + d.bluetooth_mac.c_str() + "],[" + d.driver_name.c_str() + "]";
  }
}

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream is(line); std::string op; is >> op; out.clear();
    if (op == "D") {
      int p; is >> p;
      static UISettings u; static SystemSettings s;
      std::memset(&u, p, sizeof u); std::memset(&s, p, sizeof s);
      u.SetDefaults(); s.SetDefaults();
      dump_ui(u); dump_sys(s);
      K("platform_internal", (IsAndroid() || IsApple()) ? 1 : 0);
    } else if (op == "T") {
      int v, m, e, a, b, c, n, nm; unsigned pn;
      is >> v >> m >> e >> a >> pn >> b >> c >> n >> nm;
      PageLayout l; l.valid = v; l.main = (PageLayout::Main)m; l.infobox_config.enabled = e; l.infobox_config.auto_switch = a; l.infobox_config.panel = pn; l.bottom = (PageLayout::Bottom)b;
      static InfoBoxSettings ib; ib.SetDefaults();
      static const char *names[] = {"", "Circling", "ABCDEFGHIJKLMNOPQRSTUVWXYZabcde", "x", "Aufwind-Seite mit Umlauten", "0123456789012345678901234567890", "0123456789012345678901234567890123456789"};
      for (unsigned i = 0; i < InfoBoxSettings::MAX_PANELS; i++) ib.panels[i].name = names[(i + nm) % 7];
      static char buf[256]; std::memset(buf, 0, sizeof buf);
      const char *r = l.MakeTitle(ib, std::span<char>(buf, (size_t)n), c != 0);
      out += (r == buf ? "buf:" : "const:"); out += r;
    } else if (op == "C") {
      static PageSettings p; std::memset(&p, 0, sizeof p);
      for (unsigned i = 0; i < 8; i++) { int v; is >> v; p.pages[i] = v ? PageLayout::Aux() : PageLayout::Undefined(); if (v == 2) p.pages[i].main = PageLayout::Main::HORIZON; if (v == 3) p.pages[i].bottom = PageLayout::Bottom::CROSS_SECTION; p.pages[i].infobox_config.panel = i; }
      p.n_pages = 99; p.Compress(); dump_pages(p);
    } else { std::printf("FEHLER Op %s\n", op.c_str()); return 1; }
    std::printf("%s\n", out.c_str() + ((!out.empty() && out[0] == ' ') ? 1 : 0));
  }
  return 0;
}
