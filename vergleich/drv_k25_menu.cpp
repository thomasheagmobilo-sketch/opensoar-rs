// Referenz-Treiber (Welle k25, Modul k25_menu): Menu/ExpandMacros.cpp direkt aus dem Original.
// Zeile: "<Einheit Vertikalgeschw.> <Puffergroesse> <Eingabetext hex|-> <Schluessel hexwert>...".
// Ausgabe: "<invalid 0/1> <ganzer Zielpuffer hex>"; Puffer vorab mit 0xAA gefuellt (sichtbar, was geschrieben wird).
#include "Interface.hpp"
#include "Units/Units.hpp"
#include "Units/UnitsStore.hpp"
#include "BackendComponents.hpp"
#include "DataComponents.hpp"
#include "PageActions.hpp"
#include "util/TruncateString.hpp"
#include "util/Macros.hpp"
#include "Menu/ExpandMacros.cpp"
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <cstdlib>
#include <iostream>
#include <sstream>
#include <string>
#include <vector>
MoreData *k25_basic;
DerivedInfo *k25_calculated;
ComputerSettings *k25_settings;
MapSettings *k25_map;
UISettings *k25_ui;
UIState *k25_uistate;
bool k25_movement;
BackendComponents *backend_components;
DataComponents *data_components;
RaspStore *k25_rasp;
unsigned k25_next_page;
static std::string k25_page_title;
const char *PageLayout::MakeTitle(const InfoBoxSettings &, std::span<char> buffer, const bool) const noexcept {
  CopyTruncateString(buffer.data(), buffer.size(), k25_page_title.c_str());
  return buffer.data();
}
static double D(uint64_t u) { double d; std::memcpy(&d, &u, 8); return d; }
template <class T> static T *zeroed() { void *p = ::operator new(sizeof(T)); std::memset(p, 0, sizeof(T)); return new (p) T(); }
static std::string unhex(const std::string &h) {
  std::string r; if (h == "-") return r;
  for (size_t i = 0; i + 1 < h.size(); i += 2) r.push_back((char)std::strtoul(h.substr(i, 2).c_str(), nullptr, 16));
  return r;
}
int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream is(line);
    unsigned vu, destlen; std::string in_hex;
    if (!(is >> vu >> destlen >> in_hex)) continue;
    UnitSetting s; s.distance_unit = Unit::KILOMETER; s.altitude_unit = Unit::METER; s.temperature_unit = Unit::DEGREES_CELCIUS; s.speed_unit = Unit::KILOMETER_PER_HOUR;
    s.vertical_speed_unit = (Unit)vu; s.wind_speed_unit = Unit::KILOMETER_PER_HOUR; s.task_speed_unit = Unit::KILOMETER_PER_HOUR; s.pressure_unit = Unit::HECTOPASCAL;
    s.wing_loading_unit = Unit::KG_PER_M2; s.mass_unit = Unit::KG; s.rotation_unit = Unit::RPM;
    Units::SetConfig(s);
    k25_basic = zeroed<MoreData>(); k25_calculated = zeroed<DerivedInfo>(); k25_settings = zeroed<ComputerSettings>();
    k25_map = zeroed<MapSettings>(); k25_ui = zeroed<UISettings>(); k25_uistate = zeroed<UIState>();
    k25_movement = false; k25_next_page = 0; k25_page_title.clear();
    auto *ptm = new ProtectedTaskManager(); auto *dev = new MultipleDevices(); auto *lg = new Logger(); auto *tw = new TrafficWidget();
    auto *bc = new BackendComponents(); auto *dc = new DataComponents(); auto *as = new Airspaces(); auto *wp = new Waypoints(); auto *rs = new RaspStore(); auto *mw = new MainWindow();
    backend_components = bc; data_components = dc; dc->airspaces = as; dc->waypoints = wp; k25_rasp = nullptr; CommonInterface::main_window = mw;
    k25_calculated->task_stats.start.time = TimeStamp::Undefined();
    std::string key, hv;
    while (is >> key >> hv) {
      uint64_t v = std::strtoull(hv.c_str(), nullptr, 16); bool b = v != 0;
      auto &c = *k25_calculated; auto &st = *k25_settings; auto &m = *k25_map; auto &u = *k25_ui; auto &ui = *k25_uistate;
      if (key == "task_valid") c.task_stats.task_valid = b;
      else if (key == "ord_valid") c.ordered_task_stats.task_valid = b;
      else if (key == "opt_starts") c.ordered_task_stats.has_optional_starts = b;
      else if (key == "task_type") c.common_stats.task_type = (TaskType)v;
      else if (key == "has_next") c.common_stats.active_has_next = b;
      else if (key == "has_prev") c.common_stats.active_has_previous = b;
      else if (key == "next_last") c.common_stats.next_is_last = b;
      else if (key == "prev_first") c.common_stats.previous_is_first = b;
      else if (key == "started") c.task_stats.start.time = b ? TimeStamp{FloatDuration{1}} : TimeStamp::Undefined();
      else if (key == "circling") c.circling = b;
      else if (key == "terrain_valid") c.terrain_valid = b;
      else if (key == "auto_mc") st.task.auto_mc = b;
      else if (key == "auto_mc_mode") st.task.auto_mc_mode = (TaskBehaviour::AutoMCMode)v;
      else if (key == "mc") st.polar.glide_polar_task.SetMC(D(v));
      else if (key == "stf") st.stf_switch.stf_mode = (TriState)v;
      else if (key == "flarm") { if (b) k25_basic->flarm.status.available.Update(TimeStamp{FloatDuration{1}}); else k25_basic->flarm.status.available.Clear(); }
      else if (key == "replay") k25_basic->gps.replay = b;
      else if (key == "ptm") bc->protected_task_manager = b ? ptm : nullptr;
      else if (key == "task") ptm->tm.has_task = b;
      else if (key == "adv") ptm->tm.ordered.advance.state = (TaskAdvance::State)v;
      else if (key == "as_empty") as->empty = b;
      else if (key == "wp_empty") wp->empty = b;
      else if (key == "rasp") { rs->n = (unsigned)(v >> 1); k25_rasp = (v & 1) ? rs : nullptr; }
      else if (key == "dev") bc->devices = b ? dev : nullptr;
      else if (key == "vega") dev->vega = b;
      else if (key == "logger") bc->igc_logger = b ? lg : nullptr;
      else if (key == "logger_on") lg->active = b;
      else if (key == "movement") k25_movement = b;
      else if (key == "traffic") mw->traffic = b ? tw : nullptr;
      else if (key == "tz_auto") tw->auto_zoom = b;
      else if (key == "tz_north") tw->north_up = b;
      else if (key == "full") mw->fullscreen = b;
      else if (key == "vol") u.sound.vario.volume = (uint8_t)v;
      else if (key == "vario_on") u.sound.vario.enabled = b;
      else if (key == "gauge") u.traffic.enable_gauge = b;
      else if (key == "trail") m.trail.length = (TrailSettings::Length)v;
      else if (key == "as_on") m.airspace.enable = b;
      else if (key == "as_mode") m.airspace.altitude_mode = (AirspaceDisplayMode)v;
      else if (key == "topo") m.topography_enabled = b;
      else if (key == "terrain_on") m.terrain.enable = b;
      else if (key == "autozoom") m.auto_zoom_enabled = b;
      else if (key == "label") m.waypoint.label_selection = (WaypointRendererSettings::LabelSelection)v;
      else if (key == "aux") ui.auxiliary_enabled = b;
      else if (key == "dmode") ui.force_display_mode = (DisplayMode)v;
      else if (key == "page") k25_next_page = (unsigned)v;
      else if (key == "ptitle") k25_page_title = unhex(hv);
      else { std::printf("FEHLER Schluessel %s\n", key.c_str()); return 1; }
    }
    std::string in = unhex(in_hex);
    std::vector<char> dest(destlen, (char)0xAA);
    bool invalid = ButtonLabel::ExpandMacros(in.c_str(), std::span<char>{dest.data(), dest.size()});
    std::printf("%d ", invalid ? 1 : 0);
    for (unsigned char ch : dest) std::printf("%02x", ch);
    std::printf("\n");
  }
  return 0;
}
