// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Prüftreiber w8d (EW): ruft das ORIGINAL-C++ (Declare/LinkTimeout) gegen einen Skript-Port. Ein Gerät je Zeile.
// Zeile: <op> <ws[:adv[:fail]]> <cancel> <baud> <rx> <args...>
//  reg                                          Registereintrag
//  link                                         LinkTimeout (schreibt "NMEA\r\n")
//  decl <pilot> <type> <reg> <lat:lon:name>...  Declare (Hexfelder, lat/lon als Dezimalzahl in Grad, "-" = leer)
//  rx: Skript der Empfangsdaten (Segmente durch '/'): b<hex> Bytes | T Zeitüberschreitung | A<ms> Uhr vorstellen
//  Hinweis: char ist auf Apple arm64 signed, auf Android unsigned; EW.cpp wird für den Mac-Bau mit -funsigned-char übersetzt (bau_ref_mac.sh).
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
#include "Device/Driver/EW.hpp"
#include "Device/Declaration.hpp"
#include "Waypoint/Waypoint.hpp"
#include "Logger/Settings.hpp"
#include "Plane/Plane.hpp"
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

struct Seg { char kind; std::string bytes; unsigned adv = 0; };
static std::vector<Seg> parse_script(const std::string &rx) {
  std::vector<Seg> out; if (rx == "-") return out;
  for (auto &p : split(rx, '/')) {
    Seg s; s.kind = p.empty() ? 'b' : p[0];
    if (s.kind == 'b') s.bytes = unhex(p.substr(1)); else if (s.kind == 'A') s.adv = std::strtoul(p.c_str() + 1, nullptr, 10);
    out.push_back(s);
  }
  return out;
}

struct SPort : NullPort {
  std::vector<Seg> segs; size_t si = 0; std::string buf; size_t bp = 0;
  unsigned ws = 0, wadv = 0, waits = 0, wfail = 0, wcnt = 0, baud = 0; int stops = 0, flushes = 0; std::string tx, bd;
  PortState GetState() const noexcept override { return PortState::READY; }
  std::size_t Write(std::span<const std::byte> src) override {
    if (++waits > 3000) throw HarnessStop{};
    if (wfail && ++wcnt == wfail) throw std::runtime_error("w8d write failed");
    size_t n = src.size(); if (ws && n > ws) n = ws;
    w8c_vnow_ns() += (long long)wadv * 1000000LL;
    tx.append((const char *)src.data(), n);
    return n;
  }
  void Flush() override { flushes++; }
  unsigned GetBaudrate() const noexcept override { return baud; }
  void SetBaudrate(unsigned b) override { bd += "B" + std::to_string(b) + ";"; baud = b; }
  bool StopRxThread() override { stops++; return true; }
  std::size_t Read(std::span<std::byte> dest) override {
    size_t n = std::min(dest.size(), buf.size() - bp);
    std::memcpy(dest.data(), buf.data() + bp, n); bp += n; return n;
  }
  void WaitRead(std::chrono::steady_clock::duration) override {
    if (++waits > 3000) throw HarnessStop{};
    while (bp == buf.size()) {
      if (si == segs.size()) throw DeviceTimeout{"Port read timeout"};
      const Seg &s = segs[si++];
      if (s.kind == 'T') throw DeviceTimeout{"Port read timeout"};
      if (s.kind == 'A') { w8c_vnow_ns() += (long long)s.adv * 1000000LL; continue; }
      buf = s.bytes; bp = 0;
    }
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
    if (t.size() < 5) { std::puts("BAD"); continue; }
    const std::string op = t[0];
    SPort port; SEnv env;
    { char *e; port.ws = std::strtoul(t[1].c_str(), &e, 10); if (*e == ':') { port.wadv = std::strtoul(e + 1, &e, 10); if (*e == ':') port.wfail = std::strtoul(e + 1, nullptr, 10); } }
    w8c_vnow_ns() = 1000000000000000LL;
    env.cancel_after = std::atoi(t[2].c_str());
    port.baud = std::strtoul(t[3].c_str(), nullptr, 10);
    port.segs = parse_script(t[4]);
    auto arg = [&](size_t k) -> std::string { return 5 + k < t.size() ? t[5 + k] : std::string("-"); };
    DeviceConfig cfg; cfg.Clear();
    std::string res, exc = "-";
    Device *dev = nullptr;
    try {
      if (op == "reg") {
        const DeviceRegister *r = &ew_driver;
        char b[128]; std::snprintf(b, sizeof b, "%s|%s|%x|%d", r->name, r->display_name, (unsigned)r->flags, r->CreateOnPort != nullptr); res = b;
      } else if (op == "link" || op == "decl") {
        dev = ew_driver.CreateOnPort(cfg, port);
        try {
          if (op == "link") { dev->LinkTimeout(); res = "ok"; }
          else {
            LoggerSettings ls; Plane plane; Declaration decl(ls, plane, nullptr);
            decl.pilot_name = unhex(arg(0)).c_str(); decl.aircraft_type = unhex(arg(1)).c_str(); decl.aircraft_registration = unhex(arg(2)).c_str();
            for (size_t k = 3; 5 + k < t.size(); k++) {
              std::vector<std::string> f = split(t[5 + k], ':'); f.resize(3, "-");
              Waypoint wp(GeoPoint(Angle::Degrees(std::strtod(f[1].c_str(), nullptr)), Angle::Degrees(std::strtod(f[0].c_str(), nullptr))));
              wp.name = unhex(f[2]).c_str(); decl.Append(wp);
            }
            res = dev->Declare(decl, nullptr, env) ? "1" : "0";
          }
        } catch (const HarnessStop &) { exc = "STOP"; res = "x";
        } catch (const DeviceTimeout &e) { exc = std::string("TIMEOUT:") + hexs(e.what()); res = "x";
        } catch (const OperationCancelled &) { exc = "CANCEL"; res = "x";
        } catch (const std::runtime_error &e) { exc = std::string("RT:") + hexs(e.what()); res = "x"; }
      } else res = "?";
    } catch (...) { exc = "OTHER"; }
    delete dev;
    char tail[200]; std::snprintf(tail, sizeof tail, "STP:%d FL:%d SLN:%lu CAN:%d W:%u", port.stops, port.flushes, env.sleep_ns, env.calls, port.waits);
    std::printf("%s | EX:%s TX:%s EV:%s BD:%s %s\n", res.c_str(), exc.c_str(), hexs(port.tx).c_str(), env.log.empty() ? "-" : env.log.c_str(), port.bd.empty() ? "-" : port.bd.c_str(), tail);
  }
  return 0;
}
