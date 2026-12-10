// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber k12_trace / k12_contest: ORIGINAL TraceComputer.cpp und ContestComputer.cpp direkt eingebunden.
// Zeile: K12 <enable> <handicap> <contest> <nsteps> Schritte
// Schritt: t(hex) lat(hex) lon(hex) nav_alt(hex) netto(hex) noise flags op [args]
//   flags: 0 time 1 location 2 gps_alt 3 baro_alt 4 flying 5 noise_avail
//   op: - | S (Solve) | E (SolveExhaustive) | PD t lo la al va dr (SetPredicted) | R (Reset) | CS enable handicap contest
//       | LC min_time lat lon resolution (LockedCopyTo mit Aufloesung) | LA (LockedCopyTo alle)
#include "k1_common.hpp"
#include "Computer/TraceComputer.cpp"
#include "Computer/ContestComputer.cpp"
#include "Engine/Contest/ContestManager.hpp"
#include "Engine/Contest/Solvers/Contests.hpp"
#include "Engine/Contest/Settings.hpp"
#include <sstream>
static double hex_to_double(const std::string &s) { return k1_h2d(s); }
static std::string d2h(double d) {
  uint64_t u; std::memcpy(&u, &d, 8);
  char b[24]; std::snprintf(b, sizeof b, "%016llx", (unsigned long long)u); return b;
}
static void dump_res(std::ostringstream &o, const ContestResult &r) {
  o << d2h(r.score) << "," << d2h(r.distance) << "," << d2h(r.time.count());
}
static void dump_sol(std::ostringstream &o, const ContestTraceVector &v, bool defonly = false) {
  o << v.size() << ":";
  for (unsigned i = 0; i < v.size(); ++i) {
    if (defonly && !v[i].IsDefined()) { o << (i ? ";" : "") << v[i].GetTime().count() << ",-"; continue; }   // gelöschter Punkt: Ort ist im Original nicht belegt
    o << (i ? ";" : "") << v[i].GetTime().count() << "," << d2h(v[i].GetLocation().longitude.Native()) << ","
      << d2h(v[i].GetLocation().latitude.Native());
  }
}
static void dump_best(std::ostringstream &o, const char *n, const ContestResult &r, const ContestTraceVector &s) {
  if (r.score == 0 && r.distance == 0 && s.size() == 0) return;
  o << " " << n << "=";
  dump_res(o, r);
  o << "/";
  dump_sol(o, s);
}
#define BEST(x) dump_best(o, #x, m.x.GetBestResult(), m.x.GetBestSolution())
static void dump_mgr(std::ostringstream &o, ContestManager &m, bool r) {
  o << " " << (r ? 1 : 0);
  const ContestStatistics &st = m.GetStats();
  for (unsigned i = 0; i < ContestStatistics::N; ++i) {
    o << " s" << i << "=";
    dump_res(o, st.result[i]);
    o << "/";
    dump_sol(o, st.solution[i]);
  }
  BEST(olc_sprint); BEST(olc_fai); BEST(olc_classic); BEST(olc_league); BEST(olc_plus); BEST(dmst_quad);
  BEST(xcontest_free); BEST(xcontest_triangle); BEST(dhv_xc_free); BEST(dhv_xc_triangle); BEST(sis_at);
  BEST(net_coupe); BEST(weglide_free); BEST(weglide_distance); BEST(weglide_fai); BEST(weglide_or);
  BEST(charron_small); BEST(charron_large);
}


static uint64_t mixu(uint64_t h, uint64_t v) { return (h ^ v) * 1099511628211ULL + 0x9e3779b97f4a7c15ULL; }
static uint64_t mixd(uint64_t h, double d) { uint64_t u; std::memcpy(&u, &d, 8); return mixu(h, u); }
static uint64_t hash_pts(const TracePointVector &v) {
  uint64_t h = 1469598103934665603ULL;
  for (const auto &p : v) {
    h = mixu(h, p.GetTime().count());
    h = mixd(h, p.GetLocation().longitude.Native());
    h = mixd(h, p.GetLocation().latitude.Native());
    h = mixd(h, p.GetAltitude());
    h = mixd(h, p.GetVario());
    h = mixu(h, p.engine_noise_level);
    h = mixu(h, p.drift_factor);
  }
  return h;
}
static uint64_t hash_trace(const Trace &t) {
  TracePointVector v; t.GetPoints(v);
  if (getenv("K12P")) for (auto &p : v) fprintf(stderr, "%u %016llx %016llx %016llx %016llx %u %u\n", (unsigned)p.GetTime().count(), (unsigned long long)mixd(0, p.GetLocation().longitude.Native()), (unsigned long long)mixd(0, p.GetLocation().latitude.Native()), (unsigned long long)mixd(0, p.GetAltitude()), (unsigned long long)mixd(0, p.GetVario()), (unsigned)p.engine_noise_level, (unsigned)p.drift_factor);
  return mixu(hash_pts(v), v.size());
}
static void dump_cstats(std::ostringstream &o, const ContestStatistics &st) {
  for (unsigned i = 0; i < ContestStatistics::N; ++i) {
    o << " s" << i << "="; dump_res(o, st.result[i]); o << "/"; dump_sol(o, st.solution[i]);
  }
}
static bool tri_running(ContestComputer &c) {
  ContestManager &m = c.contest_manager;
  return m.olc_fai.running || m.xcontest_triangle.running || m.dhv_xc_triangle.running || m.weglide_fai.running;
}
static TracePoint make_tp(std::istringstream &in) {
  unsigned t; std::string lo, la, al, va; unsigned dr;
  in >> t >> lo >> la >> al >> va >> dr;
  return TracePoint(k1_geo(hex_to_double(la), hex_to_double(lo)), std::chrono::duration<unsigned>(t),
                    hex_to_double(al), hex_to_double(va), dr);
}

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream in(line);
    std::string typ; in >> typ;
    unsigned en, hc, ct, n; in >> en >> hc >> ct >> n;
    auto *tc = (TraceComputer *)std::memset(::operator new(sizeof(TraceComputer)), 0, sizeof(TraceComputer));
    new (tc) TraceComputer();
    auto *cc = (ContestComputer *)std::memset(::operator new(sizeof(ContestComputer)), 0, sizeof(ContestComputer));
    new (cc) ContestComputer(tc->GetFull(), tc->GetContest(), tc->GetSprint());
    ComputerSettings settings; std::memset(&settings, 0, sizeof settings);
    settings.contest.enable = en; settings.contest.handicap = hc; settings.contest.contest = (Contest)ct;
    ContestStatistics stats; stats.Reset();   // wie DerivedInfo::Reset
    std::ostringstream o;
    MoreData basic; DerivedInfo calc;
    std::memset((void *)&basic, 0, sizeof basic); std::memset((void *)&calc, 0, sizeof calc);
    for (unsigned k = 0; k < n; k++) {
      std::string t, la, lo, al, ne; unsigned noise, flags; std::string op;
      in >> t >> la >> lo >> al >> ne >> noise >> flags >> op;
      basic.clock = TimeStamp(FloatDuration(1.0 * k));
      auto V = [&](Validity &v, int bit) { if ((flags >> bit) & 1) v.Update(basic.clock); else v.Clear(); };
      basic.time = TimeStamp(FloatDuration(hex_to_double(t))); V(basic.time_available, 0);
      basic.location = k1_geo(hex_to_double(la), hex_to_double(lo)); V(basic.location_available, 1);
      V(basic.gps_altitude_available, 2); V(basic.baro_altitude_available, 3);
      basic.nav_altitude = hex_to_double(al);
      basic.netto_vario = hex_to_double(ne);
      basic.engine_noise_level = noise; V(basic.engine_noise_level_available, 5);
      calc.flight.flying = (flags >> 4) & 1;
      bool run = tri_running(*cc);
      Serial ms_f = tc->GetFull().GetModifySerial(), ms_t = tc->GetContest().GetModifySerial();
      tc->Update(settings, basic, calc);
      if (run && (!(ms_f == tc->GetFull().GetModifySerial()) || !(ms_t == tc->GetContest().GetModifySerial()))) {
        o << " UB"; break;   // Original liest freigegebene Spurpunkte (Dreieckslöser läuft): UB, Szenario endet
      }
      o << " n" << tc->GetFull().size() << "," << tc->GetContest().size() << "," << tc->GetSprint().size();
      if (op == "S") {
        cc->Solve(settings.contest, stats); dump_cstats(o, stats);
      } else if (op == "E") {
        bool r = cc->SolveExhaustive(settings.contest, stats); o << " x" << r; dump_cstats(o, stats);
      } else if (op == "PD") {
        TracePoint p = make_tp(in); cc->SetPredicted(p);
      } else if (op == "R") {
        tc->Reset(); cc->Reset(); o << " r";
      } else if (op == "CS") {
        unsigned e2, h2, c2; in >> e2 >> h2 >> c2;
        settings.contest.enable = e2; settings.contest.handicap = h2; settings.contest.contest = (Contest)c2;
      } else if (op == "LC") {
        unsigned mt; std::string la2, lo2, rs; in >> mt >> la2 >> lo2 >> rs;
        TracePointVector v;
        tc->LockedCopyTo(v, std::chrono::duration<unsigned>(mt), k1_geo(hex_to_double(la2), hex_to_double(lo2)), hex_to_double(rs));
        o << " c" << v.size() << "," << hash_pts(v);
      } else if (op == "LA") {
        TracePointVector v; tc->LockedCopyTo(v); o << " c" << v.size() << "," << hash_pts(v);
      }
      if (k % 16 == 15 || k + 1 == n)
        o << " H" << hash_trace(tc->GetFull()) << "," << hash_trace(tc->GetContest()) << "," << hash_trace(tc->GetSprint());
    }
    ContestManager &m = cc->contest_manager;
    dump_mgr(o, m, false);
    std::cout << o.str() << "\n";
  }
}
