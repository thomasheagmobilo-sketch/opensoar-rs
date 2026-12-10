// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber k8_plane (C++-Referenz): Plane/PlaneFileGlue.cpp (Lesen/Schreiben der Profildatei) und Plane/PlaneGlue.cpp
// (FromProfile, Synchronize). Eine Zeile = ein Szenario, Operationen durch Leerzeichen, Argumente durch ':'.
// Zahlen: Hex; Doubles: Hex der Bits; Texte: Hex der Bytes ("-" = leer). Dateien nur im Scratch-Ordner ($TMPDIR).
#include "LocalPath.hpp"
#include "Plane/Plane.hpp"
#include "Plane/PlaneFileGlue.cpp"
#include "Plane/PlaneGlue.cpp"
#include "Polar/PolarGlue.cpp"
#include "Profile/Keys.hpp"
#include "Profile/Current.hpp"
#include "Profile/Profile.hpp"
#include "Engine/GlideSolvers/GlidePolar.hpp"
#include "Computer/Settings.hpp"
#include "io/FileReader.hxx"
#include <cstdio>
#include <cstdint>
#include <cstring>
#include <cstdlib>
#include <iostream>
#include <sstream>
#include <string>
#include <vector>
#include <unistd.h>

static unsigned n_message = 0;
static unsigned n_logerror = 0;
void LogError(std::exception_ptr) noexcept { ++n_logerror; }
int ShowMessageBox(const char *, const char *, unsigned) noexcept { ++n_message; return 0; }

static std::string O;
static uint64_t X(const std::string &s) { return s.empty() ? 0 : std::strtoull(s.c_str(), nullptr, 16); }
static double H(const std::string &s) { uint64_t u = X(s); double d; std::memcpy(&d, &u, 8); return d; }
static void D(double d) { uint64_t u; std::memcpy(&u, &d, 8); char b[24]; std::snprintf(b, sizeof b, "%llx", (unsigned long long)u); O += b; }
static void U(uint64_t v) { char b[24]; std::snprintf(b, sizeof b, "%llx", (unsigned long long)v); O += b; }
static void SP() { O += ' '; }
static std::string TXT(const std::string &s) { std::string r; if (s == "-") return r; for (size_t i = 0; i + 1 < s.size(); i += 2) r += (char)std::strtol(s.substr(i, 2).c_str(), nullptr, 16); return r; }
static void raw(const void *p, size_t n) { char b[4]; for (size_t i = 0; i < n; i++) { std::snprintf(b, sizeof b, "%02x", ((const unsigned char *)p)[i]); O += b; } }

static std::string dir_, file_, missing_;
static void put_file(const std::string &content) { FILE *f = std::fopen(file_.c_str(), "wb"); if (f) { std::fwrite(content.data(), 1, content.size(), f); std::fclose(f); } }

static void dump(const Plane &p) {
  raw(p.registration.c_str(), 32); SP(); raw(p.competition_id.c_str(), 6); SP(); raw(p.type.c_str(), 32); SP(); raw(p.polar_name.c_str(), 32); SP();
  for (int i = 0; i < 3; i++) { D(p.polar_shape[i].v); SP(); D(p.polar_shape[i].w); SP(); }
  D(p.polar_shape.reference_mass); SP(); D(p.empty_mass); SP(); D(p.dry_mass_obsolete); SP(); D(p.max_ballast); SP(); D(p.max_speed); SP(); D(p.wing_area); SP();
  U(p.dump_time); SP(); U(p.handicap); SP(); U(p.weglide_glider_type);
}

int main() {
  const char *td = std::getenv("TMPDIR"); dir_ = td && *td ? td : "/tmp";
  SetSingleDataPath(Path(dir_.c_str()));
  file_ = dir_ + "/k8_plane_" + std::to_string((long)getpid()) + ".txt";
  missing_ = dir_ + "/k8_plane_" + std::to_string((long)getpid()) + "_fehlt/x.txt";
  std::string line;
  while (std::getline(std::cin, line)) {
    O.clear();
    std::istringstream is(line); std::string opfull;
    Plane *pl = (Plane *)std::calloc(1, sizeof(Plane));
    Profile::map.Clear(); n_message = 0;
    while (is >> opfull) {
      std::vector<std::string> parts; size_t s0 = 0, q;
      while ((q = opfull.find(':', s0)) != std::string::npos) { parts.push_back(opfull.substr(s0, q - s0)); s0 = q + 1; }
      parts.push_back(opfull.substr(s0));
      std::string op = parts[0]; std::vector<std::string> a(parts.begin() + 1, parts.end());
      auto arg = [&](size_t i) -> std::string { return i < a.size() ? a[i] : std::string(); };
      Plane &p = *pl;
      if (op == "ky") {
        O += ProfileKeys::Polar; SP(); O += ProfileKeys::PolarID; SP(); O += ProfileKeys::AircraftReg; SP(); O += ProfileKeys::CompetitionId; SP();
        O += ProfileKeys::AircraftType; SP(); O += ProfileKeys::PolarName; SP(); O += ProfileKeys::SafteySpeed; SP(); O += ProfileKeys::CrewWeightTemplate; SP();
        O += ProfileKeys::BallastSecsToEmpty; SP(); O += ProfileKeys::Handicap; SP(); O += ProfileKeys::WeGlideAircraftType;
      } else if (op == "pn") { std::memset((void *)&p, 0, sizeof p); Profile::map.Clear(); n_message = 0; dump(p);
      } else if (op == "sd") {
        std::string n = arg(0); double v = H(arg(1));
        if (n == "p0v") p.polar_shape[0].v = v; else if (n == "p0w") p.polar_shape[0].w = v; else if (n == "p1v") p.polar_shape[1].v = v;
        else if (n == "p1w") p.polar_shape[1].w = v; else if (n == "p2v") p.polar_shape[2].v = v; else if (n == "p2w") p.polar_shape[2].w = v;
        else if (n == "rm") p.polar_shape.reference_mass = v; else if (n == "em") p.empty_mass = v; else if (n == "dm") p.dry_mass_obsolete = v;
        else if (n == "mb") p.max_ballast = v; else if (n == "ms") p.max_speed = v; else if (n == "wa") p.wing_area = v;
        dump(p);
      } else if (op == "su") {
        std::string n = arg(0); unsigned v = (unsigned)X(arg(1));
        if (n == "dt") p.dump_time = v; else if (n == "hc") p.handicap = v; else if (n == "wg") p.weglide_glider_type = v;
        dump(p);
      } else if (op == "st") {
        std::string n = arg(0), t = TXT(arg(1));
        char *d = nullptr; size_t cap = 0;
        if (n == "rg") { d = p.registration.buffer(); cap = 32; } else if (n == "ci") { d = p.competition_id.buffer(); cap = 6; }
        else if (n == "ty") { d = p.type.buffer(); cap = 32; } else if (n == "pn") { d = p.polar_name.buffer(); cap = 32; }
        if (d) { std::memset(d, 0, cap); std::memcpy(d, t.data(), t.size() < cap ? t.size() : cap); }
        dump(p);
      } else if (op == "pr") { put_file(TXT(arg(0))); bool r = PlaneGlue::ReadFile(p, Path(file_.c_str())); U(r); SP(); dump(p);
      } else if (op == "px") { bool r = PlaneGlue::ReadFile(p, Path(missing_.c_str())); U(r); SP(); dump(p);
      } else if (op == "pw") {
        PlaneGlue::WriteFile(p, Path(file_.c_str()));
        FILE *f = std::fopen(file_.c_str(), "rb"); std::string c; if (f) { char b[512]; size_t n; while ((n = std::fread(b, 1, sizeof b, f)) > 0) c.append(b, n); std::fclose(f); }
        raw(c.data(), c.size());
      } else if (op == "pt") {
        PlaneGlue::WriteFile(p, Path(file_.c_str()));
        Plane *q = (Plane *)std::calloc(1, sizeof(Plane)); bool r = PlaneGlue::ReadFile(*q, Path(file_.c_str())); U(r); SP(); dump(*q); std::free(q);
      } else if (op == "pe") {
        try { PlaneGlue::WriteFile(p, Path(missing_.c_str())); O += 'K'; } catch (...) { O += 'E'; }
      } else if (op == "mk") { std::string k = TXT(arg(0)), v = TXT(arg(1)); Profile::map.Set(k.c_str(), v.c_str()); O += 'm';
      } else if (op == "mp") { put_file(TXT(arg(0))); Profile::map.SetPath("PlanePath", Path(file_.c_str())); O += 'm';
      } else if (op == "mq") { Profile::map.SetPath("PlanePath", Path(missing_.c_str())); O += 'm';
      } else if (op == "pg") { PlaneGlue::FromProfile(p, Profile::map); dump(p); SP(); U(n_message);
      } else if (op == "sy") {
        double mc = H(arg(0)), bugs = H(arg(1)), ballast = H(arg(2));
        GlidePolar gp(mc, bugs, ballast);
        ComputerSettings *cs = (ComputerSettings *)std::calloc(1, sizeof(ComputerSettings));
        cs->contest.handicap = (unsigned)X(arg(3));
        PlaneGlue::Synchronize(p, *cs, gp);
        U(cs->contest.handicap); SP(); raw(cs->plane.registration.c_str(), 32); SP(); raw(cs->plane.competition_id.c_str(), 6); SP();
        raw(cs->plane.type.c_str(), 32); SP(); U(cs->plane.weglide_glider_type); SP();
        U(gp.IsValid()); SP(); D(gp.GetMC()); SP(); D(gp.GetBugs()); SP(); D(gp.GetBallast()); SP(); D(gp.GetBallastRatio()); SP();
        D(gp.GetReferenceMass()); SP(); D(gp.GetEmptyMass()); SP(); D(gp.GetCrewMass()); SP(); D(gp.GetWingArea()); SP();
        D(gp.GetVMin()); SP(); D(gp.GetVMax()); SP(); D(gp.GetVBestLD()); SP(); D(gp.GetBestLD()); SP(); D(gp.GetSBestLD()); SP();
        D(gp.GetSMin()); SP(); D(gp.GetSMax()); SP(); D(gp.GetCruiseEfficiency()); SP(); D(gp.GetTotalMass()); SP();
        D(gp.GetCoefficients().a); SP(); D(gp.GetCoefficients().b); SP(); D(gp.GetCoefficients().c); SP();
        D(gp.GetRealCoefficients().a); SP(); D(gp.GetRealCoefficients().b); SP(); D(gp.GetRealCoefficients().c);
        std::free(cs);
      } else O += '?';
      O += ' ';
    }
    std::cout << O << "\n"; std::free(pl);
  }
  std::remove(file_.c_str());
}
