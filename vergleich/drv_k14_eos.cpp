// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Prüftreiber k14 (LX Eos/Era): ORIGINAL LXEosDeclare.cpp + LXEosDownload.cpp (+ LXEosDevice.cpp aus libref_mac.a) gegen den Skript-Port. Die Binärpakete stehen in TX (Hex).
// Zeile: ee <ws[:adv[:fail[:limbo[:fin]]]]> <cancel> <baud> <rx> <befehl> <args>...
//  edecl <pilot> <typ> <kennz> <wbnr> [<lat>:<lon>:<namehex>:<shape 0-3>:<radius>:<elev|->]...   (Texte hex, "-" = leer)
//  elist                      ReadFlightList
//  edl <flightid> <size> <ok|bad> DownloadFlight (Zieldatei in $TMPDIR bzw. in nicht vorhandenem Ordner)
#include <cstdint>
#include "k14_harness.hpp"
#include <unistd.h>
#include <cmath>
#include "Device/Port/Port.hpp"
#include "Device/RecordedFlight.hpp"
#include "system/Path.hpp"
#include "io/BufferedOutputStream.hxx"
#include "io/FileOutputStream.hxx"
#include "util/AllocatedArray.hxx"
#include "util/ByteOrder.hxx"
#include "util/ScopeExit.hxx"
#include "Device/Driver/LX_EOS/LXEosDevice.hpp"
#include "Device/Driver/LX_EOS/LXEosDeclare.cpp"
#include "Device/Driver/LX_EOS/LXEosDownload.cpp"

// WriteAndWaitForACK/CopyStringSpacePadded/ConvertCoord kommen aus dem Original LXEosDevice.cpp (libref_mac.a)

static std::string tmpname() {
  const char *t = getenv("TMPDIR"); std::string d = t && *t ? t : "/tmp";
  return d + "/k14_eos_out.igc";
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
    LXEosDevice dev(port);
    std::string res, exc = "-";
    const std::string &op = t[5];
    try {
      if (op == "edecl" && t.size() >= 10) {
        LoggerSettings ls; Plane plane; Declaration decl(ls, plane, nullptr);
        decl.pilot_name = unhex(t[6]).c_str(); decl.aircraft_type = unhex(t[7]).c_str();
        decl.aircraft_registration = unhex(t[8]).c_str(); decl.competition_id = unhex(t[9]).c_str();
        for (size_t k = 10; k < t.size(); k++) {
          std::vector<std::string> f = split(t[k], ':'); f.resize(6, "-");
          Waypoint wp(GeoPoint(Angle::Degrees(std::strtod(f[1].c_str(), nullptr)), Angle::Degrees(std::strtod(f[0].c_str(), nullptr))));
          wp.name = unhex(f[2]).c_str();
          if (f[5] != "-") { wp.has_elevation = true; wp.elevation = std::strtod(f[5].c_str(), nullptr); }
          decl.Append(wp);
          decl.turnpoints.back().shape = (Declaration::TurnPoint::Shape)std::strtoul(f[3].c_str(), nullptr, 10);
          decl.turnpoints.back().radius = (unsigned)std::strtoul(f[4].c_str(), nullptr, 10);
        }
        res = dev.Declare(decl, nullptr, env) ? "D1" : "D0";
      } else if (op == "elist") {
        RecordedFlightList list; std::memset((void *)&list, 0, sizeof list);
        bool ok = dev.ReadFlightList(list, env);
        std::string r = std::string(ok ? "L1" : "L0") + ":" + std::to_string(list.size());
        for (unsigned i = 0; i < list.size(); i++) {
          const auto &f = list[i]; char b[200];
          std::snprintf(b, sizeof b, ";%u,%u-%u-%u/%d,%u:%u:%u,%u:%u:%u,%u", (unsigned)f.internal.lx_eos.flight_id, (unsigned)f.date.year, (unsigned)f.date.month, (unsigned)f.date.day,
                        (int)f.date.day_of_week, (unsigned)f.start_time.hour, (unsigned)f.start_time.minute, (unsigned)f.start_time.second,
                        (unsigned)f.end_time.hour, (unsigned)f.end_time.minute, (unsigned)f.end_time.second, (unsigned)f.internal.lx_eos.file_size);
          r += b;
        }
        res = r;
      } else if (op == "edl" && t.size() >= 9) {
        std::string fn = t[8] == "ok" ? tmpname() : "/nonexistent_k14/x.igc"; unlink(fn.c_str());
        RecordedFlightInfo fi; std::memset((void *)&fi, 0, sizeof fi);
        fi.internal.lx_eos.flight_id = (uint16_t)std::strtoul(t[6].c_str(), nullptr, 10);
        fi.internal.lx_eos.file_size = (uint32_t)std::strtoul(t[7].c_str(), nullptr, 10);
        try { bool ok = dev.DownloadFlight(fi, Path(fn.c_str()), env); res = ok ? "W1" : "W0"; }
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
