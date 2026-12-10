// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Prüftreiber k14 (DumpPort): ORIGINAL Device/Port/DumpPort.cpp um den Skript-Port; Protokollzeilen werden aufgezeichnet.
// Zeile: dp <ws[:adv[:fail[:limbo[:fin]]]]> <cancel> <baud> <rx> <befehl>...
//  befehle: ll 3002 x WaitRead mit Timeout-Fang (Wachhund 3000 Zugriffe -> STOP)  w<hex> Write | rd<n> Read | wr<ms> WaitRead | dr Drain | fl Flush | gb GetBaudrate | sb<n> SetBaudrate
//           sx StopRxThread | st StartRxThread | gs GetState | wc WaitConnected | d0 Disable | ef EnableForever
//           et<ms> EnableTemporarily (nur 0 oder >= 3600000: deterministisch) | ie IsEnabled
#include "k14_harness.hpp"
#include <cstdarg>
#include <fmt/format.h>
#include "LogFile.hpp"
std::string g_log;
void LogString(std::string_view s) noexcept { g_log.append(s); g_log += '\n'; }
void LogFormat(const char *fmt, ...) noexcept { char b[512]; va_list ap; va_start(ap, fmt); vsnprintf(b, sizeof b, fmt, ap); va_end(ap); g_log += b; g_log += '\n'; }
void LogVFmt(fmt::string_view format_str, fmt::format_args args) noexcept {   // wie LogFile.cpp
  fmt::memory_buffer buffer; fmt::vformat_to(std::back_inserter(buffer), format_str, args); LogString({buffer.data(), buffer.size()}); }
#include "Device/Port/DumpPort.cpp"

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream is(line); std::vector<std::string> t; std::string w; while (is >> w) t.push_back(w);
    if (t.size() < 5) { std::puts("BAD"); continue; }
    auto sp = std::make_unique<SPort>(); SPort &port = *sp; SEnv env; k14_setup(port, env, t);
    g_log.clear();
    DumpPort dp(std::move(sp));
    std::string res, exc = "-";
    try {
      for (size_t k = 5; k < t.size(); k++) {
        const std::string &c = t[k]; if (!res.empty()) res += ';';
        auto num = [&](size_t off) { return std::strtoul(c.c_str() + off, nullptr, 10); };
        if (c[0] == 'w' && c[1] != 'r' && c[1] != 'c') { std::string d = unhex(c.substr(1)); res += "W" + std::to_string(dp.Write(std::span<const std::byte>((const std::byte *)d.data(), d.size()))); }
        else if (c.rfind("rd", 0) == 0) { std::vector<std::byte> b(num(2)); size_t n = dp.Read(std::span<std::byte>(b.data(), b.size())); res += "R" + std::to_string(n) + ":" + hexs(std::string((const char *)b.data(), n)); }
        else if (c.rfind("wr", 0) == 0) { dp.WaitRead(std::chrono::milliseconds(num(2))); res += "WR"; }
        else if (c == "ll") { for (int i = 0; i < 3002; i++) { try { dp.WaitRead(std::chrono::milliseconds(1)); } catch (const DeviceTimeout &) {} } res += "WL"; }
        else if (c == "dr") res += dp.Drain() ? "D1" : "D0";
        else if (c == "fl") { dp.Flush(); res += "FL"; }
        else if (c == "gb") res += "B" + std::to_string(dp.GetBaudrate());
        else if (c.rfind("sb", 0) == 0) { dp.SetBaudrate(num(2)); res += "SB"; }
        else if (c == "sx") res += dp.StopRxThread() ? "X1" : "X0";
        else if (c == "st") res += dp.StartRxThread() ? "S1" : "S0";
        else if (c == "gs") res += "GS" + std::to_string((int)dp.GetState());
        else if (c == "wc") res += dp.WaitConnected(env) ? "C1" : "C0";
        else if (c == "d0") { dp.Disable(); res += "OFF"; }
        else if (c == "ef") { dp.EnableForever(); res += "ON"; }
        else if (c.rfind("et", 0) == 0) { dp.EnableTemporarily(std::chrono::milliseconds(num(2))); res += "ET"; }
        else if (c == "ie") res += dp.IsEnabled() ? "E1" : "E0";
      }
    } K14_CATCHA(exc, res)
    res += " LOG:" + hexs(g_log);
    std::puts(k14_tail(res, exc, port, env).c_str());
    // port gehört dp; der Zeiger bleibt bis zum Ende der Schleife gültig
  }
  return 0;
}
