// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber k8_team (C++-Referenz): TeamCode (Base-36, Peilung/Abstand) und TeamCodeSettings.
// Eine Zeile = ein Szenario, Operationen durch Leerzeichen, Argumente durch ':' (Hex; Doubles als Bitmuster; Texte als Hex-Bytes, "-" = leer, "." = nullptr).
#include "TeamCode/TeamCode.cpp"
#include "TeamCode/Settings.cpp"
#include "Geo/GeoPoint.hpp"
#include "Math/Angle.hpp"
#include <cstdio>
#include <cstdint>
#include <cstring>
#include <cstdlib>
#include <iostream>
#include <sstream>
#include <string>
#include <vector>

static std::string O;
static uint64_t X(const std::string &s) { return s.empty() ? 0 : std::strtoull(s.c_str(), nullptr, 16); }
static double H(const std::string &s) { uint64_t u = X(s); double d; std::memcpy(&d, &u, 8); return d; }
static void D(double d) { uint64_t u; std::memcpy(&u, &d, 8); char b[24]; std::snprintf(b, sizeof b, "%llx", (unsigned long long)u); O += b; }
static void U(uint64_t v) { char b[24]; std::snprintf(b, sizeof b, "%llx", (unsigned long long)v); O += b; }
static void SP() { O += ' '; }
static std::string TXT(const std::string &s) { std::string r; if (s == "-") return r; for (size_t i = 0; i + 1 < s.size(); i += 2) r += (char)std::strtol(s.substr(i, 2).c_str(), nullptr, 16); return r; }
static void raw(const void *p, size_t n) { char b[4]; for (size_t i = 0; i < n; i++) { std::snprintf(b, sizeof b, "%02x", ((const unsigned char *)p)[i]); O += b; } }

static void dump(const TeamCodeSettings &s) {
  U((uint32_t)s.team_code_reference_waypoint); SP(); raw(&s.team_flarm_callsign, sizeof s.team_flarm_callsign); SP();
  raw(&s.team_code, 10); SP(); U(s.team_code.IsDefined()); SP(); U(s.team_flarm_id.IsDefined());
}

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    O.clear();
    std::istringstream is(line); std::string opfull;
    TeamCodeSettings *ts = (TeamCodeSettings *)std::calloc(1, sizeof(TeamCodeSettings));
    while (is >> opfull) {
      std::vector<std::string> parts; size_t s0 = 0, q;
      while ((q = opfull.find(':', s0)) != std::string::npos) { parts.push_back(opfull.substr(s0, q - s0)); s0 = q + 1; }
      parts.push_back(opfull.substr(s0));
      std::string op = parts[0]; std::vector<std::string> a(parts.begin() + 1, parts.end());
      auto arg = [&](size_t i) -> std::string { return i < a.size() ? a[i] : std::string(); };
      TeamCode &tc = ts->team_code;
      if (op == "tn") { std::memset((void *)ts, 0, sizeof *ts); dump(*ts);
      } else if (op == "tk") { tc.Clear(); dump(*ts);
      } else if (op == "tc") { std::string t = TXT(arg(0)); tc.Update(t.c_str()); dump(*ts);
      } else if (op == "tu") { tc.Update(Angle::Native(H(arg(0))), H(arg(1))); dump(*ts);
      } else if (op == "tg") { D(tc.GetBearing().Native()); SP(); D(tc.GetRange()); SP(); U(tc.IsDefined()); SP(); raw(tc.GetCode(), std::strlen(tc.GetCode()));
      } else if (op == "tl") {
        GeoPoint ref(Angle::Native(H(arg(0))), Angle::Native(H(arg(1))));
        GeoPoint r = tc.GetLocation(ref); D(r.longitude.Native()); SP(); D(r.latitude.Native());
      } else if (op == "ts") { ts->SetDefaults(); dump(*ts);
      } else if (op == "tf") {
        std::string name = TXT(arg(1)); bool nul = arg(1) == ".";
        FlarmId id; { uint32_t v = (uint32_t)X(arg(0)); std::memcpy((void *)&id, &v, 4); }
        ts->TrackFlarm(id, nul ? nullptr : name.c_str()); dump(*ts); SP(); U(ts->team_flarm_id == id);
        uint32_t v; std::memcpy(&v, (void *)&ts->team_flarm_id, 4); SP(); U(v);
      } else if (op == "tr") { ts->team_code_reference_waypoint = (int)(uint32_t)X(arg(0)); dump(*ts);
      } else O += '?';
      O += ' ';
    }
    std::cout << O << "\n"; std::free(ts);
  }
}
