// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Prüftreiber k14 (klein): CaiGpsNav (EnableNMEA) und Vega::VolatileData (CopyFrom/SendTo) im ORIGINAL-C++ gegen den Skript-Port.
// Zeile: <op> <ws[:adv[:fail]]> <cancel> <baud> <rx> <args...>
//  cairegs                              Registereintrag
//  caien                                EnableNMEA
//  vegacopy <v_stf> <terrain> <circ>    CopyFrom, Ausgabe stf,terrain,circling
//  vegadef                              Standardwerte mc,qnh,terrain,stf,circling
//  vegasend <mc> <qnh> <terr> <stf> <circ>   SendTo
#include "k14_harness.hpp"
#include "Device/Driver/CaiGpsNav.hpp"
#include "Device/Driver/Vega/Volatile.hpp"
#include "NMEA/Derived.hpp"

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream is(line); std::vector<std::string> t; std::string w; while (is >> w) t.push_back(w);
    if (t.size() < 5) { std::puts("BAD"); continue; }
    const std::string op = t[0];
    SPort port; SEnv env; k14_setup(port, env, t);
    auto arg = [&](size_t k) -> std::string { return 5 + k < t.size() ? t[5 + k] : std::string("0"); };
    DeviceConfig cfg; cfg.Clear();
    std::string res, exc = "-";
    try {
      if (op == "cairegs") {
        const DeviceRegister *r = &gps_nav_driver;
        char b[128]; std::snprintf(b, sizeof b, "%s|%s|%x|%d", r->name, r->display_name, (unsigned)r->flags, r->CreateOnPort != nullptr); res = b;
      } else if (op == "caien") {
        Device *dev = gps_nav_driver.CreateOnPort(cfg, port);
        try { res = dev->EnableNMEA(env) ? "1" : "0"; } K14_CATCH(exc, res)
        delete dev;
      } else if (op == "vegacopy") {
        DerivedInfo d; d.V_stf = std::strtod(arg(0).c_str(), nullptr); d.terrain_altitude = std::strtod(arg(1).c_str(), nullptr); d.circling = arg(2) != "0";
        Vega::VolatileData v; v.CopyFrom(d);
        char b[128]; std::snprintf(b, sizeof b, "%u,%d,%d", v.stf, v.terrain_altitude, (int)v.circling); res = b;
      } else if (op == "vegadef") {
        Vega::VolatileData v; char b[128]; std::snprintf(b, sizeof b, "%u,%u,%d,%u,%d", v.mc, v.qnh, v.terrain_altitude, v.stf, (int)v.circling); res = b;
      } else if (op == "vegasend") {
        Vega::VolatileData v; v.mc = std::strtoul(arg(0).c_str(), nullptr, 10); v.qnh = std::strtoul(arg(1).c_str(), nullptr, 10);
        v.terrain_altitude = std::strtol(arg(2).c_str(), nullptr, 10); v.stf = std::strtoul(arg(3).c_str(), nullptr, 10); v.circling = arg(4) != "0";
        try { v.SendTo(port, env); res = "ok"; } K14_CATCH(exc, res)
      } else res = "?";
    } catch (...) { exc = "OTHER"; }
    std::puts(k14_tail(res, exc, port, env).c_str());
  }
  return 0;
}
