// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Prüftreiber k14 (LXNAV Nano): ORIGINAL NanoDeclare.cpp + NanoLogger.cpp + NMEAWriter.cpp + NMEAReader.cpp (Android-Zweig der
// Prüfsumme) gegen den Skript-Port. NowUTC() ist die Wanduhr: hier fest vorgegeben (g_now, Unix-Sekunden).
// Zeile: nn <ws[:adv[:fail[:limbo[:fin]]]]> <cancel> <baud> <rx> <befehl> <args>...
//  decl <now> <pilot> <copilot> <typ> <kennz> <wettbewerbsnr> [<lat>:<lon>:<namehex>]...   (alle Texte hex, "-" = leer)
//  list                       ReadFlightList
//  dl <dateinamehex> <ok|bad> DownloadFlight (Zieldatei in $TMPDIR bzw. in nicht vorhandenem Ordner)
#include <cstdint>
#include <string_view>
#include <concepts>
#ifdef __APPLE__
#define K14_WAR_APPLE 1
#endif
#undef __APPLE__   // Android-Maßstab: NMEAChecksum(const char *) läuft bis zum NUL (nicht der Mac-Umweg bis '*')
#include "NMEA/Checksum.hpp"
#ifdef K14_WAR_APPLE   // nur auf dem Mac wieder setzen (Linux/NDK kennt __sincos nicht)
#define __APPLE__ 1
#endif
#include "k14_harness.hpp"
#include <unistd.h>
#include "Device/Port/Port.hpp"
#include "Device/RecordedFlight.hpp"
#include "Device/Util/NMEAWriter.hpp"
#include "time/BrokenDateTime.hpp"
#include "system/Path.hpp"
#include "io/BufferedOutputStream.hxx"
#include "io/FileOutputStream.hxx"
#include "util/StringCompare.hxx"
#include "util/SpanCast.hxx"
#include "NMEA/InputLine.hpp"
#include <string.h>
#include <stdlib.h>
#include <stdio.h>
static long long g_now = 0;
#define NowUTC() FromUnixTime(g_now)
#undef __APPLE__
#include "Device/Util/NMEAReader.cpp"
#include "Device/Util/NMEAWriter.cpp"
#include "Device/Driver/LX/NanoDeclare.cpp"
#include "Device/Driver/LX/NanoLogger.cpp"
#undef NowUTC

static std::string tmpname() {
  const char *t = getenv("TMPDIR"); std::string d = t && *t ? t : "/tmp";
  return d + "/k14_nano_out.igc";
}
static std::string readfile(const std::string &fn) {
  std::string c; FILE *f = fopen(fn.c_str(), "rb");
  if (f) { char b[4096]; size_t n; while ((n = fread(b, 1, sizeof b, f)) > 0) c.append(b, n); fclose(f); }
  return c;
}

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream is(line); std::vector<std::string> t; std::string w; while (is >> w) t.push_back(w);
    if (t.size() < 6) { std::puts("BAD"); continue; }
    SPort port; SEnv env; k14_setup(port, env, t);
    std::string res, exc = "-";
    const std::string &op = t[5];
    try {
      if (op == "decl" && t.size() >= 11) {
        g_now = std::strtoll(t[6].c_str(), nullptr, 10);
        LoggerSettings ls; Plane plane; Declaration decl(ls, plane, nullptr);
        decl.pilot_name = unhex(t[7]).c_str(); decl.copilot_name = unhex(t[8]).c_str();
        decl.aircraft_type = unhex(t[9]).c_str(); decl.aircraft_registration = unhex(t[10]).c_str();
        decl.competition_id = unhex(t[11]).c_str();
        for (size_t k = 12; k < t.size(); k++) {
          std::vector<std::string> f = split(t[k], ':'); f.resize(3, "-");
          Waypoint wp(GeoPoint(Angle::Degrees(std::strtod(f[1].c_str(), nullptr)), Angle::Degrees(std::strtod(f[0].c_str(), nullptr))));
          wp.name = unhex(f[2]).c_str(); decl.Append(wp);
        }
        res = Nano::Declare(port, decl, env) ? "D1" : "D0";
      } else if (op == "list") {
        RecordedFlightList list; std::memset((void *)&list, 0, sizeof list);
        auto dump = [&]() {
          std::string r = ":" + std::to_string(list.size());
          for (unsigned i = 0; i < list.size(); i++) {
            const auto &f = list[i]; char b[200];
            std::snprintf(b, sizeof b, ";%s,%u-%u-%u,%u:%u:%u,%u:%u:%u", hexs(f.internal.lx.nano_filename).c_str(), (unsigned)f.date.year, (unsigned)f.date.month, (unsigned)f.date.day,
                          (unsigned)f.start_time.hour, (unsigned)f.start_time.minute, (unsigned)f.start_time.second, (unsigned)f.end_time.hour, (unsigned)f.end_time.minute, (unsigned)f.end_time.second);
            r += b;
          }
          return r;
        };
        try { bool ok = Nano::ReadFlightList(port, list, env); res = std::string(ok ? "L1" : "L0") + dump(); }
        catch (...) { res = "L" + dump(); throw; }
      } else if (op == "dl" && t.size() >= 8) {
        std::string fn = t[7] == "ok" ? tmpname() : "/nonexistent_k14/x.igc"; unlink(fn.c_str());
        RecordedFlightInfo fi; std::memset((void *)&fi, 0, sizeof fi);
        std::string nm = unhex(t[6]); std::memcpy(fi.internal.lx.nano_filename, nm.data(), std::min<size_t>(nm.size(), 15));
        bool ok = false;
        try { ok = Nano::DownloadFlight(port, fi, Path(fn.c_str()), env); res = ok ? "W1" : "W0"; }
        catch (...) { res = "W"; std::string c = readfile(fn); res += ":" + hexs(c) + ":" + std::to_string(access((fn + ".tmp").c_str(), F_OK) == 0); unlink(fn.c_str()); unlink((fn + ".tmp").c_str()); throw; }
        std::string c = readfile(fn);
        res += ":" + hexs(c) + ":" + std::to_string(access((fn + ".tmp").c_str(), F_OK) == 0);
        unlink(fn.c_str()); unlink((fn + ".tmp").c_str());
      } else res = "BADOP";
    } K14_CATCHA(exc, res)
    std::puts(k14_tail(res, exc, port, env).c_str());
  }
  return 0;
}
