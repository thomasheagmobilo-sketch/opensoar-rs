// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Prüftreiber w8e (FreeVario): bindet das ORIGINAL FreeVario.cpp ein (mit schlanken Stubs statt Interface/CalculationThread/
// Protection/InputEvents/Message/LogFile, siehe ref/fv_stub) und ruft es gegen einen Skript-Port. Ein Gerät je Zeile.
// Zeile: <op> <ws> <cancel> <clk> <args...>   (ws/cancel/clk wie devdrv3)
//  reg
//  parse <hex|-> <mcav> <mc> <bgav> <bg> <qav> <q> <fm>     ParseNMEA, Ausgangszustand der Einstellungen; Ausgabe: Ergebnis + Zustand
//  snsr <tevav> <tev> <netto>                               OnSensorUpdate
//  calc <baroav> <baro> <gpsav> <gps> <aglv> <agl> <tav> <tC> <tas> <gsav> <gs> <vstf> <circ> <avg> <mcav> <mc> <qav> <q>   OnCalculatedUpdate
//  pmc <v> | pbug <v> | pqnh <v>                            PutMacCready / PutBugs / PutQNH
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
#include "Device/Driver/FreeVario.cpp"

struct HarnessStop {};
static std::string hexs(const std::string &s) { std::string r; char b[4]; for (unsigned char c : s) { std::snprintf(b, sizeof b, "%02x", c); r += b; } return r.empty() ? "-" : r; }
static std::string unhex(const std::string &t) { std::string r; if (t == "-") return r; for (size_t i = 0; i + 1 < t.size(); i += 2) r += (char)std::strtoul(t.substr(i, 2).c_str(), nullptr, 16); return r; }
static std::string bits(double d) { uint64_t u; std::memcpy(&u, &d, 8); char b[24]; std::snprintf(b, sizeof b, "%016llx", (unsigned long long)u); return b; }

struct SPort : NullPort {
  unsigned ws = 0, wadv = 0, waits = 0, wfail = 0, wcnt = 0; std::string tx;
  PortState GetState() const noexcept override { return PortState::READY; }
  std::size_t Write(std::span<const std::byte> src) override {
    if (++waits > 3000) throw HarnessStop{};
    if (wfail && ++wcnt == wfail) throw std::runtime_error("w8e write failed");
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
    auto f = [&](size_t k) { return std::strtod(arg(k).c_str(), nullptr); };
    auto on = [&](size_t k) { return std::atoi(arg(k).c_str()) != 0; };
    auto dumpst = [&]() { return std::string(" ST:" + std::to_string(info.settings.mac_cready_available.IsValid()) + "," + bits(info.settings.mac_cready) + "," +
                 std::to_string(info.settings.mac_cready_available.ToInteger()) + "," +
                 std::to_string(info.settings.bugs_available.IsValid()) + "," + bits(info.settings.bugs) + "," +
                 std::to_string(info.settings.bugs_available.ToInteger()) + "," +
                 std::to_string(info.settings.qnh_available.IsValid()) + "," + bits(info.settings.qnh.GetHectoPascal()) + "," +
                 std::to_string(info.settings.qnh_available.ToInteger()) + "," + std::to_string((int)info.switch_state.flight_mode)); };
    DeviceConfig cfg; cfg.Clear();
    std::string res, exc = "-", st;
    Device *dev = nullptr;
    try {
      if (op == "reg") {
        const DeviceRegister *r = &free_vario_driver;
        char b[128]; std::snprintf(b, sizeof b, "%s|%s|%x|%d", r->name, r->display_name, (unsigned)r->flags, r->CreateOnPort != nullptr); res = b;
      } else {
        dev = free_vario_driver.CreateOnPort(cfg, port);
        try {
          if (op == "parse") {
            if (on(1)) info.settings.mac_cready_available.Update(info.clock);
            info.settings.mac_cready = f(2);
            if (on(3)) info.settings.bugs_available.Update(info.clock);
            info.settings.bugs = f(4);
            if (on(5)) info.settings.qnh_available.Update(info.clock);
            info.settings.qnh = AtmosphericPressure::HectoPascal(f(6));
            info.switch_state.flight_mode = (SwitchState::FlightMode)std::atoi(arg(7).c_str());
            std::string l = unhex(arg(0));
            bool r = dev->ParseNMEA(l.c_str(), info);
            res = r ? "1" : "0";
          } else if (op == "snsr") {
            static MoreData basic; std::memset((void *)&basic, 0, sizeof(NMEAInfo));
            basic.clock = info.clock;
            if (on(0)) basic.total_energy_vario_available.Update(basic.clock);
            basic.total_energy_vario = f(1);
            basic.netto_vario = f(2);
            dev->OnSensorUpdate(basic); res = "ok";
          } else if (op == "calc") {
            static MoreData basic; std::memset((void *)&basic, 0, sizeof(NMEAInfo));
            static DerivedInfo calc; std::memset((void *)&calc, 0, sizeof calc);
            basic.clock = info.clock;
            if (on(0)) basic.baro_altitude_available.Update(basic.clock);
            basic.baro_altitude = f(1);
            if (on(2)) basic.gps_altitude_available.Update(basic.clock);
            basic.gps_altitude = f(3);
            calc.altitude_agl_valid = on(4);
            calc.altitude_agl = f(5);
            basic.temperature_available = on(6);
            basic.temperature = Temperature::FromCelsius(f(7));
            basic.true_airspeed = f(8);
            if (on(9)) basic.ground_speed_available.Update(basic.clock);
            basic.ground_speed = f(10);
            calc.V_stf = f(11);
            calc.circling = on(12);
            calc.average = f(13);
            if (on(14)) basic.settings.mac_cready_available.Update(basic.clock);
            basic.settings.mac_cready = f(15);
            if (on(16)) basic.settings.qnh_available.Update(basic.clock);
            basic.settings.qnh = AtmosphericPressure::HectoPascal(f(17));
            dev->OnCalculatedUpdate(basic, calc); res = "ok";
          } else if (op == "pmc") { res = dev->PutMacCready(f(0), env) ? "1" : "0";
          } else if (op == "pbug") { res = dev->PutBugs(f(0), env) ? "1" : "0";
          } else if (op == "pqnh") { res = dev->PutQNH(AtmosphericPressure::HectoPascal(f(0)), env) ? "1" : "0";
          } else res = "?";
        } catch (const HarnessStop &) { exc = "STOP"; res = "x";
        } catch (const DeviceTimeout &e) { exc = std::string("TIMEOUT:") + hexs(e.what()); res = "x";
        } catch (const OperationCancelled &) { exc = "CANCEL"; res = "x";
        } catch (const std::runtime_error &e) { exc = std::string("RT:") + hexs(e.what()); res = "x"; }
        if (op == "parse") st = dumpst();
      }
    } catch (...) { exc = "OTHER"; }
    delete dev;
    char tail[200]; std::snprintf(tail, sizeof tail, "AL:%u SLN:%lu CAN:%d W:%u", (unsigned)info.alive.ToInteger(), env.sleep_ns, env.calls, port.waits);
    std::printf("%s | EX:%s TX:%s EV:%s %s%s\n", res.c_str(), exc.c_str(), hexs(port.tx).c_str(), env.log.empty() ? "-" : env.log.c_str(), tail, st.c_str());
  }
  return 0;
}
