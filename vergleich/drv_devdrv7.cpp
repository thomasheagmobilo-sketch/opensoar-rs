// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Prüftreiber w8d (CaiLNav): ruft das ORIGINAL-C++ (OnCalculatedUpdate) gegen einen Skript-Port. Ein Gerät je Zeile.
// Zeile: <op> <ws> <cancel> <clk> <args...>   (ws/cancel/clk wie devdrv3)
//  reg                                         Registereintrag
//  cai <loc> <lat> <lon> <tim> <y:mo:d:h:mi:s> <gs> <trk> <var?> <var> <dlat|inv> <dlon> <alt>
//      loc/tim/var? = 0|1 (Validity), Winkel in Grad, gs in m/s, d* = Ziel (location_remaining), alt = min_arrival_altitude
#include <algorithm>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <iostream>
#include <sstream>
#include <string>
#include <vector>
#include <span>
#include <functional>
#include <stdexcept>
#include "Device/Driver.hpp"
#include "Device/Config.hpp"
#include "Device/Driver/CaiLNav.hpp"
#include "NMEA/MoreData.hpp"
#include "NMEA/Derived.hpp"
#include "Device/Port/NullPort.hpp"
#include "Device/Error.hpp"
#include "Operation/Operation.hpp"
#include "Operation/Cancelled.hpp"
#include "NMEA/Info.hpp"
#include "RadioFrequency.hpp"
#include "TransponderCode.hpp"
#include "time/TimeoutClock.hpp"

struct HarnessStop {};
static Device *g_dev = nullptr; static NMEAInfo *g_info = nullptr;
static std::string hexs(const std::string &s) { std::string r; char b[4]; for (unsigned char c : s) { std::snprintf(b, sizeof b, "%02x", c); r += b; } return r.empty() ? "-" : r; }
static std::string unhex(const std::string &t) { std::string r; if (t == "-") return r; for (size_t i = 0; i + 1 < t.size(); i += 2) r += (char)std::strtoul(t.substr(i, 2).c_str(), nullptr, 16); return r; }
static std::vector<std::string> split(const std::string &s, char c) { std::vector<std::string> v; std::string cur; for (char ch : s) { if (ch == c) { v.push_back(cur); cur.clear(); } else cur += ch; } v.push_back(cur); return v; }

struct SPort : NullPort {
  unsigned ws = 0, wadv = 0, waits = 0, wfail = 0, wcnt = 0; std::string tx; 
  PortState GetState() const noexcept override { return PortState::READY; }
  std::size_t Write(std::span<const std::byte> src) override {
    if (++waits > 3000) throw HarnessStop{};
    if (wfail && ++wcnt == wfail) throw std::runtime_error("w8d write failed");
    size_t n = src.size(); if (ws && n > ws) n = ws;
    w8c_vnow_ns() += (long long)wadv * 1000000LL;
    tx.append((const char *)src.data(), n);
    return n;
  }
};

struct SEnv : OperationEnvironment {
  mutable int calls = 0; int cancel_after = 0; unsigned long sleep_ns = 0; std::string log;
  bool IsCancelled() const noexcept override { calls++; return cancel_after && calls >= cancel_after; }
  void SetCancelHandler(std::function<void()>) noexcept override {}
  void Sleep(std::chrono::steady_clock::duration d) noexcept override { sleep_ns += std::chrono::duration_cast<std::chrono::nanoseconds>(d).count(); }
  void SetErrorMessage(const char *t) noexcept override { log += "ER" + hexs(t) + ";"; }
  void SetText(const char *) noexcept override {}
  void SetProgressRange(unsigned n) noexcept override { log += "PR" + std::to_string(n) + ";"; }
  void SetProgressPosition(unsigned n) noexcept override { log += "PP" + std::to_string(n) + ";"; }
};

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream is(line); std::vector<std::string> t; std::string w; while (is >> w) t.push_back(w);
    if (t.size() < 4) { std::puts("BAD"); continue; }
    const std::string op = t[0];
    SPort port; SEnv env;
    { char *e; port.ws = std::strtoul(t[1].c_str(), &e, 10); if (*e == ':') { port.wadv = std::strtoul(e + 1, &e, 10); if (*e == ':') port.wfail = std::strtoul(e + 1, nullptr, 10); } }
    w8c_vnow_ns() = 1000000000000000LL;
    env.cancel_after = std::atoi(t[2].c_str());
    static NMEAInfo info; std::memset((void *)&info, 0, sizeof info);
    info.clock = TimeStamp{FloatDuration{std::atof(t[3].c_str())}};
    auto arg = [&](size_t k) -> std::string { return 4 + k < t.size() ? t[4 + k] : std::string("-"); };
    DeviceConfig cfg; cfg.Clear();
    std::string res, exc = "-";
        Device *dev = nullptr;
    try {
      if (op == "reg") {
        const DeviceRegister *r = &cai_lnav_driver;
        char b[128]; std::snprintf(b, sizeof b, "%s|%s|%x|%d", r->name, r->display_name, (unsigned)r->flags, r->CreateOnPort != nullptr); res = b;
      } else if (op == "cai") {
        dev = cai_lnav_driver.CreateOnPort(cfg, port);
        static MoreData basic; std::memset((void *)&basic, 0, sizeof(NMEAInfo));
        static DerivedInfo calc;
        basic.clock = info.clock;
        if (std::atoi(arg(0).c_str())) basic.location_available.Update(basic.clock);
        basic.location = GeoPoint(Angle::Degrees(std::strtod(arg(2).c_str(), nullptr)), Angle::Degrees(std::strtod(arg(1).c_str(), nullptr)));
        if (std::atoi(arg(3).c_str())) basic.time_available.Update(basic.clock);
        { unsigned y, mo, d, h, mi, se; std::sscanf(arg(4).c_str(), "%u:%u:%u:%u:%u:%u", &y, &mo, &d, &h, &mi, &se);
          basic.date_time_utc.year = y; basic.date_time_utc.month = mo; basic.date_time_utc.day = d;
          basic.date_time_utc.hour = h; basic.date_time_utc.minute = mi; basic.date_time_utc.second = se; }
        basic.ground_speed = std::strtod(arg(5).c_str(), nullptr);
        basic.track = Angle::Degrees(std::strtod(arg(6).c_str(), nullptr));
        if (std::atoi(arg(7).c_str())) basic.variation_available.Update(basic.clock);
        basic.variation = Angle::Degrees(std::strtod(arg(8).c_str(), nullptr));
        ElementStat &leg = calc.task_stats.current_leg;
        if (arg(9) == "inv") leg.location_remaining = GeoPoint::Invalid();
        else leg.location_remaining = GeoPoint(Angle::Degrees(std::strtod(arg(10).c_str(), nullptr)), Angle::Degrees(std::strtod(arg(9).c_str(), nullptr)));
        leg.solution_planned.min_arrival_altitude = std::strtod(arg(11).c_str(), nullptr);
        try { dev->OnCalculatedUpdate(basic, calc); res = "ok"; exc = "-";
        } catch (const HarnessStop &) { exc = "STOP"; res = "x";
        } catch (const DeviceTimeout &e) { exc = std::string("TIMEOUT:") + hexs(e.what()); res = "x";
        } catch (const OperationCancelled &) { exc = "CANCEL"; res = "x";
        } catch (const std::runtime_error &e) { exc = std::string("RT:") + hexs(e.what()); res = "x"; }
      } else res = "?";
    } catch (...) { exc = "OTHER"; }
    delete dev;
    char tail[200]; std::snprintf(tail, sizeof tail, "AL:%u SLN:%lu CAN:%d W:%u", (unsigned)info.alive.ToInteger(), env.sleep_ns, env.calls, port.waits);
    std::printf("%s | EX:%s TX:%s EV:%s %s\n", res.c_str(), exc.c_str(), hexs(port.tx).c_str(), env.log.empty() ? "-" : env.log.c_str(), tail);
  }
  return 0;
}
