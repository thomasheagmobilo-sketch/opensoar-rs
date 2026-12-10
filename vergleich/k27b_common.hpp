#pragma once
// Gemeinsamer Teil der Referenz-Treiber drv_k27b_*.cpp. Eingabezeile: <ereignis> <misc hex|-> <Zustand...>, jede Zeile
// ist fuer sich vollstaendig. Ausgabe: Einstellungen danach | Protokoll der Aufrufe (hex).
#include <iostream>
#include <string>
#include <vector>

static std::string Txt(const std::string &s) {
  if (s == "-") return {};
  std::string r; for (size_t i = 0; i + 1 < s.size(); i += 2) r.push_back((char)strtoul(s.substr(i, 2).c_str(), nullptr, 16));
  return r;
}
struct K27bEreignis { const char *name; void (*fn)(const char *); };

static int k27b_lauf(const K27bEreignis *ev, size_t n) {
  static BackendComponents bc; static DataComponents dc;
  backend_components = &bc; data_components = &dc;
  dc.waypoints = std::make_unique<K27bWaypoints>(); dc.airspaces = std::make_unique<K27bAirspaces>();
  std::string line;
  while (std::getline(std::cin, line)) {
    std::vector<std::string> t; { size_t p = 0; while (p <= line.size()) { size_t q = line.find(' ', p); if (q == std::string::npos) q = line.size(); t.push_back(line.substr(p, q - p)); p = q + 1; } }
    void (*fn)(const char *) = nullptr;
    for (size_t i = 0; i < n; ++i) if (t[0] == ev[i].name) fn = ev[i].fn;
    if (!fn) { puts("BAD"); continue; }
    const std::string misc = Txt(t[1]);
    size_t i = 1;
    auto u = [&] { return (unsigned)strtoul(t[++i].c_str(), nullptr, 10); };
    auto d = [&] { return strtod(t[++i].c_str(), nullptr); };
    auto &c = CommonInterface::computer; auto &m = CommonInterface::map; auto &s = CommonInterface::ui.sound;
    std::memset((void *)&m, 0, sizeof(m)); std::memset((void *)&s, 0, sizeof(s));
    W.tm = u(); W.adv = u(); W.mode = u(); W.checkord = u(); W.locav = u(); W.wpok = u(); W.taskok = u(); W.started = u();
    W.alt = d(); W.gs = d(); W.time = d(); W.utc = (int)strtol(t[++i].c_str(), nullptr, 10); W.mc = d(); W.vstep = d();
    W.saveok = u(); W.warn = u(); W.soon = u(); W.pad = u();
    s.vario.enabled = u(); s.vario.volume = u(); s.sound_deadband = u();
    m.trail.length = (TrailSettings::Length)u(); m.topography_enabled = u(); m.terrain.enable = u();
    m.waypoint.label_selection = (WaypointRendererSettings::LabelSelection)u();
    m.airspace.altitude_mode = (AirspaceDisplayMode)u();
    m.cruise_orientation = (MapOrientation)u(); m.circling_orientation = (MapOrientation)u();
    m.airspace.enable = u();
    c.task.auto_mc = u(); c.polar.bugs = d(); c.polar.glide_polar_task.ballast = d(); c.forecast_temperature.v = d();
    c.polar.glide_polar_task.mc = W.mc; c.utc_offset = W.utc;
    CommonInterface::basic.location_available = W.locav;
    CommonInterface::calculated.ordered_task_stats.start = {W.started, W.alt, W.gs, W.time};
    bc.protected_task_manager.reset(); if (W.tm) bc.protected_task_manager = std::make_unique<K27bProtectedTaskManager>();
    MapFileChanged = WaypointFileChanged = AirspaceFileChanged = AirfieldFileChanged = false;
    k27b_log.clear();
    fn(misc.c_str());
    printf("%d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d ", (int)s.vario.enabled, (int)s.vario.volume, (int)s.sound_deadband,
      (int)m.trail.length, (int)m.topography_enabled, (int)m.terrain.enable, (int)m.waypoint.label_selection,
      (int)m.airspace.altitude_mode, (int)m.cruise_orientation, (int)m.circling_orientation, (int)m.airspace.enable,
      (int)c.task.auto_mc, (int)MapFileChanged, (int)WaypointFileChanged, (int)AirspaceFileChanged, (int)AirfieldFileChanged);
    printf("%s %s %s | ", bits(c.polar.bugs).c_str(), bits(c.polar.glide_polar_task.ballast).c_str(), bits(c.forecast_temperature.v).c_str());
    if (k27b_log.empty()) printf("-"); else for (unsigned char ch : k27b_log) printf("%02x", ch);
    printf("\n");
  }
  return 0;
}
