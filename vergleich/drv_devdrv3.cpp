// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Prüftreiber w8d (kleine Funk-/Register-Treiber: Generic, NmeaOut, XCOM760, ATR833, später weitere): ruft das ORIGINAL-C++ gegen einen Skript-Port.
// Zeile: <op> <ws> <cancel> <clk> <args...>
//  ws "n[:adv[:fail]]": max. Bytes je Write, adv = virtuelle ms je Write, fail = k-ter Write wirft runtime_error; cancel: IsCancelled ab k-tem Aufruf wahr (0 = nie); clk: info.clock in Sekunden
//  reg <g|n|x|a>              Registereintrag: Name|Anzeigename|Flags|CreateOnPort!=0
//  gparse <hex>               Generic: ParseNMEA (AbstractDevice-Standardwerte der Put*-Aufrufe gehören zu Driver.cpp, nicht hierher)
//  xvol <n> | xaf <khz> | xsf <khz>          XCOM760
//  arx <hexchunk,hexchunk..>  ATR833 DataReceived, danach Info-Zustand
//  aaf <khz> | asf <khz> | aen | alink | atick   ATR833 Senden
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
#include "Device/Driver/Generic.hpp"
#include "Device/Driver/NmeaOut.hpp"
#include "Device/Driver/XCOM760.hpp"
#include "Device/Driver/ATR833/Register.hpp"
#include "Device/Port/NullPort.hpp"
#include "Device/Error.hpp"
#include "Operation/Operation.hpp"
#include "Operation/Cancelled.hpp"
#include "NMEA/Info.hpp"
#include "RadioFrequency.hpp"
#include "TransponderCode.hpp"
#include "time/TimeoutClock.hpp"

struct HarnessStop {};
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
    tx.append((const char *)src.data(), n); return n;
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

static const DeviceRegister *regs(char c) { return c == 'g' ? &generic_driver : c == 'n' ? &nmea_out_driver : c == 'x' ? &xcom760_driver : &atr833_driver; }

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
        const DeviceRegister *r = regs(arg(0)[0]);
        char b[128]; std::snprintf(b, sizeof b, "%s|%s|%x|%d", r->name, r->display_name, (unsigned)r->flags, r->CreateOnPort != nullptr); res = b;
      } else if (op == "gparse") {
        dev = generic_driver.CreateOnPort(cfg, port); std::string l = unhex(arg(0)); res = dev->ParseNMEA(l.c_str(), info) ? "1" : "0";
      } else if (op == "xvol" || op == "xaf" || op == "xsf") {
        dev = xcom760_driver.CreateOnPort(cfg, port); unsigned v = (unsigned)std::strtoul(arg(0).c_str(), nullptr, 10);
        if (op == "xvol") res = dev->PutVolume(v, env) ? "1" : "0";
        else { RadioFrequency f = RadioFrequency::FromKiloHertz(v); res = (op == "xaf" ? dev->PutActiveFrequency(f, "n", env) : dev->PutStandbyFrequency(f, "n", env)) ? "1" : "0"; }
      } else {
        dev = atr833_driver.CreateOnPort(cfg, port);
        if (op == "arx") {
          std::string r; for (auto &c : split(arg(0), ',')) { std::string d = unhex(c); r += dev->DataReceived(std::span<const std::byte>((const std::byte *)d.data(), d.size()), info) ? "1" : "0"; }
          res = r.empty() ? "-" : r;
        } else if (op == "aaf" || op == "asf") { RadioFrequency f = RadioFrequency::FromKiloHertz((unsigned)std::strtoul(arg(0).c_str(), nullptr, 10)); res = (op == "aaf" ? dev->PutActiveFrequency(f, "n", env) : dev->PutStandbyFrequency(f, "n", env)) ? "1" : "0";
        } else if (op == "aen") { res = dev->EnableNMEA(env) ? "1" : "0";
        } else if (op == "alink") { dev->LinkTimeout(); res = "-";
        } else if (op == "atick") { dev->OnSysTicker(); dev->OnSysTicker(); res = "-";
        } else res = "?";
      }
    } catch (const HarnessStop &) { exc = "STOP";
    } catch (const DeviceTimeout &e) { exc = std::string("TIMEOUT:") + hexs(e.what());
    } catch (const OperationCancelled &) { exc = "CANCEL";
    } catch (const std::runtime_error &e) { exc = std::string("RT:") + hexs(e.what());
    } catch (...) { exc = "OTHER"; }
    delete dev;
    const auto &s = info.settings;
    char tail[400]; std::snprintf(tail, sizeof tail, "AL:%u HA:%u AF:%u HS:%u SF:%u SW:%u SLN:%lu CAN:%d W:%u", (unsigned)info.alive.ToInteger(), (unsigned)s.has_active_frequency.ToInteger(), (s.active_frequency.IsDefined() ? s.active_frequency.GetKiloHertz() : 0u), (unsigned)s.has_standby_frequency.ToInteger(), (s.standby_frequency.IsDefined() ? s.standby_frequency.GetKiloHertz() : 0u), (unsigned)s.swap_frequencies.ToInteger(), env.sleep_ns, env.calls, port.waits);
    std::printf("%s | EX:%s TX:%s EV:%s %s\n", res.c_str(), exc.c_str(), hexs(port.tx).c_str(), env.log.empty() ? "-" : env.log.c_str(), tail);
  }
  return 0;
}
