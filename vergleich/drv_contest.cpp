// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber für engine_contest: ruft das ORIGINAL-C++ (ContestManager, alle Solver, Retrospective).
// Eine Eingabezeile = ein Szenario, eine Ausgabezeile.
#include <algorithm>
#include <array>
#include <cassert>
#include <chrono>
#include <cmath>
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <forward_list>
#include <iostream>
#include <memory>
#include <sstream>
#include <string>
#include <vector>
#include <list>
#include <optional>
#include <span>
#include <string_view>
#include <functional>
#include <map>
#include <set>
#include <unordered_map>
#include <variant>
#include <type_traits>
#include <utility>
#include <numeric>
#include <limits>
#include <ranges>
#include <iterator>
#include <tuple>
#include <mutex>
#include <atomic>
#include <new>
#include <cstdlib>
#include "util/RadixTree.hpp"
#include "util/QuadTree.hxx"
#include "Engine/Waypoint/Waypoint.hpp"
#include "RadioFrequency.hpp"
#include "Geo/Flat/TaskProjection.hpp"
#include "util/Serial.hpp"
#include "util/StaticString.hxx"
#include "util/StringAPI.hxx"
#include <boost/intrusive/list.hpp>
#include <boost/intrusive/set.hpp>
#include "util/NonCopyable.hpp"
#include "util/Sanitizer.hxx"
#include "util/SliceAllocator.hxx"
#include "time/Stamp.hpp"
#include "Engine/Trace/Point.hpp"
#include "Engine/Trace/Vector.hpp"
// Zugriff auf private Member über -fno-access-control (bau_ref_mac.sh)
#include "Engine/Waypoint/Waypoints.hpp"
#include "Engine/Trace/Trace.hpp"
#include "Engine/Contest/ContestManager.hpp"
#include "Engine/Contest/Solvers/Contests.hpp"
#include "Engine/Contest/Settings.hpp"
#include "Engine/Contest/Solvers/Retrospective.hpp"
#include "Engine/Contest/Solvers/OLCTriangleRules.hpp"


static double hex_to_double(const std::string &s) {
  uint64_t u = std::stoull(s, nullptr, 16);
  double d; std::memcpy(&d, &u, 8); return d;
}
static std::string d2h(double d) {
  uint64_t u; std::memcpy(&u, &d, 8);
  char b[24]; std::snprintf(b, sizeof b, "%016llx", (unsigned long long)u); return b;
}
static GeoPoint geo(double lon, double lat) {
  return GeoPoint(Angle::Degrees(lon), Angle::Degrees(lat));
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

static TracePoint make_tp(std::istringstream &in) {
  unsigned t; std::string lo, la, al, va; unsigned dr;
  in >> t >> lo >> la >> al >> va >> dr;
  return TracePoint(geo(hex_to_double(lo), hex_to_double(la)), std::chrono::duration<unsigned>(t),
                    hex_to_double(al), hex_to_double(va), dr);
}

// Modus "Z": ContestManager. Z <contest> <predict_triangle> <handicap> <incremental> <ops...>
static std::string run_contest(std::istringstream &in, unsigned sprint_window = 7200) {
  std::ostringstream o;
  unsigned c, pt, hc, inc;
  in >> c >> pt >> hc >> inc;
  // Spuren wie TraceComputer (full/contest/sprint)
  Trace full(std::chrono::duration<unsigned>(120), Trace::null_time, 1024);
  Trace tri({}, Trace::null_time, 256);
  Trace sprint({}, std::chrono::duration<unsigned>(sprint_window), 128); /* cova9: Modus ZW setzt ein anderes Zeitfenster */
  for (Trace *t : {&full, &tri, &sprint}) { t->average_delta_time = std::chrono::duration<unsigned>(0); t->average_delta_distance = 0; }
  // Das Original lässt best_solution unbelegt (Reset löscht nur best_result): Speicher vorher nullen,
  // damit nie undefiniertes Verhalten gelesen wird; Rust startet mit leerer Lösung
  void *mem = std::calloc(1, sizeof(ContestManager));
  ContestManager &m = *new (mem) ContestManager((Contest)c, full, tri, sprint, pt != 0);
  m.SetIncremental(inc != 0);
  m.SetHandicap(hc);
  std::string op;
  while (in >> op) {
    if (op == "P") {
      TracePoint p = make_tp(in);
      bool run = m.olc_fai.running || m.xcontest_triangle.running || m.dhv_xc_triangle.running || m.weglide_fai.running;
      Serial ms_f = full.GetModifySerial(), ms_t = tri.GetModifySerial();
      full.push_back(p); tri.push_back(p); sprint.push_back(p);
      if (run && (!(ms_f == full.GetModifySerial()) || !(ms_t == tri.GetModifySerial()))) {
        // Original liest hier freigegebene Spurpunkte (Dreieckslöser läuft, Master dünnt aus): UB, Szenario endet
        o << " UB"; break;
      }
    } else if (op == "U") {
      bool r = m.UpdateIdle(false); dump_mgr(o, m, r);
    } else if (op == "X") {
      bool r = m.SolveExhaustive(); dump_mgr(o, m, r);
    } else if (op == "XL") {
      unsigned it, ts; in >> it >> ts;
      bool r = m.SolveExhaustive(it, ts); dump_mgr(o, m, r);
    } else if (op == "PD") {
      TracePoint p = make_tp(in);
      m.SetPredicted(p); dump_mgr(o, m, false);
    } else if (op == "R") {
      m.Reset(); dump_mgr(o, m, false);
    } else if (op == "SC") {
      unsigned k; in >> k; m.SetContest((Contest)k); o << " sc";
    } else if (op == "SH") {
      unsigned k; in >> k; m.SetHandicap(k); o << " sh";
    } else if (op == "SI") {
      unsigned k; in >> k; m.SetIncremental(k != 0); o << " si";
    } else if (op == "G") {
      // Zusatzabfragen: aktueller Pfad, Ergebnis, Spurpunktzahl, Stufenzahl (cova)
      auto cd = [&](const char *n, ContestDijkstra &c) {
        o << " " << n << "="; dump_sol(o, c.GetCurrentPath());
        if (c.GetCurrentPath().size() >= c.num_stages) { o << "/"; dump_res(o, c.CalculateResult()); }
        o << "/" << c.n_points << "," << c.num_stages;
      };
      auto tri = [&](const char *n, TriangleContest &c) {
        o << " " << n << "=";
        if (c.solution.size() == 5) dump_sol(o, c.GetCurrentPath()); else o << "-";
        if (c.n_points >= 1) { o << "/"; dump_res(o, c.CalculateResult()); }
        o << "/" << c.n_points;
      };
      cd("c", m.olc_classic); cd("s", m.olc_sprint); cd("q", m.dmst_quad); cd("x", m.xcontest_free);
      tri("f", m.olc_fai); tri("xt", m.xcontest_triangle); tri("wf", m.weglide_fai); tri("dt", m.dhv_xc_triangle);
      o << " lg="; dump_sol(o, m.olc_league.GetCurrentPath(), true); o << "/"; dump_res(o, m.olc_league.CalculateResult());
      o << " pl="; dump_sol(o, m.olc_plus.GetCurrentPath()); o << "/"; dump_res(o, m.olc_plus.CalculateResult());
      o << " wl="; dump_sol(o, m.weglide_free.GetCurrentPath());
      if (m.weglide_free.GetCurrentPath().size() >= 1) { o << "/"; dump_res(o, m.weglide_free.CalculateResult()); }
    } else if (op == "SV") {
      /* cova2: einzelnen Löser direkt rufen (FAILED-Zweige) */
      unsigned k, ex; in >> k >> ex;
      bool run = m.olc_fai.running || m.xcontest_triangle.running || m.dhv_xc_triangle.running || m.weglide_fai.running;
      if ((k == 5 || k == 6 || k == 7) && run) { o << " sv-skip"; }
      else {
        SolverResult r = k == 0 ? m.olc_classic.Solve(ex != 0) : k == 1 ? m.olc_sprint.Solve(ex != 0) : k == 2 ? m.dmst_quad.Solve(ex != 0)
                       : k == 3 ? m.xcontest_free.Solve(ex != 0) : k == 4 ? m.olc_plus.Solve(ex != 0) : k == 6 ? m.charron_small.Solve(ex != 0) : k == 7 ? m.charron_large.Solve(ex != 0)
                       : k == 8 ? m.olc_league.Solve(ex != 0) : k == 9 ? m.weglide_free.Solve(ex != 0) : m.olc_fai.Solve(ex != 0);   /* cova14: 6-9 */
        o << " sv=" << (r == SolverResult::VALID ? 1 : r == SolverResult::FAILED ? 2 : 3);
      }
    } else if (op == "UT") {
      /* w23: OLCSprint::UpdateTrace direkt (master.size() < 2 -> ClearTrace) */
      unsigned fo; in >> fo;
      m.olc_sprint.UpdateTrace(fo != 0);
      o << " ut" << m.olc_sprint.n_points;
    } else if (op == "TD") {
      /* cova4: Spuren leeren, waehrend ein Dreiecksloeser laeuft; danach jeden Dreiecksloeser einmal mit
         zu kleiner Master-Spur rufen (nur ClearTrace, kein Zugriff auf die freigegebenen Punkte) */
      bool run = m.olc_fai.running || m.xcontest_triangle.running || m.dhv_xc_triangle.running || m.weglide_fai.running;
      full.clear(); tri.clear(); sprint.clear();
      SolverResult a = m.olc_fai.Solve(false), b = m.xcontest_triangle.Solve(false), c2 = m.dhv_xc_triangle.Solve(false), d = m.weglide_fai.Solve(false);
      o << " td" << (run ? 1 : 0) << (int)a << (int)b << (int)c2 << (int)d;
    } else if (op == "TS") {
      /* cova14: nach TD (Spuren geleert, Dreiecksloeser lief): jeden Dreiecksloeser direkt rufen, aber nur wenn das ohne
         Zugriff auf freigegebene Punkte geht (laeuft nicht oder n_points < 3), Ergebnis ausgeben */
      unsigned ex; in >> ex;
      TriangleContest *ts[4] = {&m.olc_fai, &m.xcontest_triangle, &m.dhv_xc_triangle, &m.weglide_fai};
      o << " ts";
      for (TriangleContest *t : ts) {
        if (!t->running || t->n_points < 3) o << (int)t->Solve(ex != 0); else o << "x";
      }
    } else if (op == "TR") {
      /* mut2: Ergebnis der Dreiecksloeser OLC-FAI/WeGlide-FAI nach TD (is_complete/is_closed-Reste); XContest nicht (n_points=0 -> UB) */
      TriangleContest *ts[2] = {&m.olc_fai, &m.weglide_fai};
      o << " tr";
      for (TriangleContest *t : ts) {
        if (t->solution.size() == 5) { o << "/"; dump_res(o, t->CalculateResult()); } else o << "/-";
      }
    } else if (op == "TC") {
      bool run = m.olc_fai.running || m.xcontest_triangle.running || m.dhv_xc_triangle.running || m.weglide_fai.running;
      full.clear(); tri.clear(); sprint.clear();
      if (run) { o << " UB"; break; }
      o << " tc";
    } else { std::fprintf(stderr, "unbekannte Operation %s\n", op.c_str()); std::exit(2); }
  }
  m.~ContestManager();
  std::free(mem);
  return o.str();
}

// Modus "M": Einzelbausteine (ContestResult, ContestStatistics, Settings, ContestToString)
static std::string run_misc(std::istringstream &in) {
  std::ostringstream o;
  ContestStatistics st;
  for (unsigned i = 0; i < 4; ++i) {
    std::string a, b, c; unsigned n; in >> a >> b >> c >> n;
    st.result[i].score = hex_to_double(a); st.result[i].distance = hex_to_double(b);
    st.result[i].time = FloatDuration(hex_to_double(c));
    st.solution[i].clear();
    for (unsigned k = 0; k < n; ++k) {
      unsigned t; std::string lo, la; in >> t >> lo >> la;
      ContestTracePoint p; p.time = std::chrono::duration<unsigned>(t); p.location = geo(hex_to_double(lo), hex_to_double(la));
      st.solution[i].push_back(p);
    }
  }
  for (int idx = -1; idx < 4; ++idx) {
    o << " i" << idx << "="; dump_res(o, st.GetResult(idx)); o << "/"; dump_sol(o, st.GetSolution(idx));
  }
  for (unsigned i = 0; i < 4; ++i) {
    o << " r" << i << "=" << (st.result[i].IsDefined() ? 1 : 0) << "," << d2h(st.result[i].GetSpeed());
    if (st.solution[i].size() >= 2) {
      const ContestTracePoint &x = st.solution[i][0], &y = st.solution[i][1];
      o << "," << (x.IsOlderThan(y) ? 1 : 0) << (x.IsNewerThan(y) ? 1 : 0) << (x.IsDefined() ? 1 : 0)
        << "," << d2h(x.DistanceTo(y.location));
      if (!x.IsNewerThan(y)) o << "," << y.DeltaTime(x).count();
    }
  }
  ContestSettings s; s.SetDefaults();
  o << " set=" << s.enable << s.predict << (unsigned)s.contest << "," << s.handicap;
  for (unsigned i = 0; i < 20; ++i) {
    const char *n = ContestToString((Contest)i);
    o << " " << (n ? n : "null") << ":" << (i < 16 ? 1 : 0);
  }
  return o.str();
}

// Modus "T": Retrospective. T <n_wp> {lon lat}* <n_samples> {lon lat}*
static std::string run_retro(std::istringstream &in) {
  std::ostringstream o;
  unsigned nw; in >> nw;
  Waypoints wps;
  std::vector<GeoPoint> wl;
  for (unsigned i = 0; i < nw; ++i) {
    std::string lo, la; in >> lo >> la;
    wl.push_back(geo(hex_to_double(lo), hex_to_double(la)));
    Waypoint w(geo(hex_to_double(lo), hex_to_double(la)));
    w.id = 0; w.flat_location = FlatGeoPoint(0, 0);
    wps.Append(std::move(w));
  }
  wps.Optimise();
  Retrospective r(wps);
  double sr, at; std::string a, b;
  in >> a >> b;
  /* mut2: "D" = Suchradius exakt gleich dem Abstand der Wegpunkte 1 und 2 (Grenzfall dist_wpwp == search_range) */
  sr = a == "D" ? wl[1].Distance(wl[2]) : hex_to_double(a); at = hex_to_double(b);
  r.search_range = sr; r.angle_tolerance = Angle::Degrees(at);
  unsigned ns; in >> ns;
  for (unsigned i = 0; i < ns; ++i) {
    std::string lo, la; in >> lo >> la;
    if (lo == "CLR") { r.Reset(); o << " c"; continue; }
    bool ch = r.UpdateSample(geo(hex_to_double(lo), hex_to_double(la)));
    o << " " << (ch ? 1 : 0);
  }
  auto l = r.getNearWaypointList();
  double da, dc; r.CalcDistances(da, dc);
  o << " |" << l.size() << "|" << d2h(da) << "," << d2h(dc);
  bool first = true;
  for (auto &n : l) {
    o << ";" << n.waypoint->id << "," << d2h(n.location.longitude.Native()) << "," << d2h(n.location.latitude.Native())
      << "," << d2h(n.range) << "," << d2h(n.leg_in) << "," << d2h(n.actual_in) << "," << (first ? std::string("-") : d2h(n.bearing.Native()));
    first = false;
  }
  return o.str();
}

// Modus "E" (mut2): Iterationsreihenfolge der kopierten unordered_map wie in NavDijkstra::DijkstraMap
// (reserve(4093), max_load_factor 1e10). E <n> {stage point}*  -> Reihenfolge der Kopie "stage,point" je Knoten
static std::string run_edgeorder(std::istringstream &in) {
  struct Hash { std::size_t operator()(ScanTaskPoint p) const noexcept { return p.Key(); } };
  struct Equal { bool operator()(ScanTaskPoint a, ScanTaskPoint b) const noexcept { return a.Key() == b.Key(); } };
  std::unordered_map<ScanTaskPoint, unsigned, Hash, Equal> src;
  src.reserve(4093); src.max_load_factor(1e10);
  unsigned n; in >> n;
  for (unsigned i = 0; i < n; ++i) { unsigned st, pt; in >> st >> pt; src.emplace(ScanTaskPoint(st, pt), i); }
  const std::unordered_map<ScanTaskPoint, unsigned, Hash, Equal> copy = src;
  std::ostringstream o;
  for (auto &kv : copy) o << kv.first.GetStageNumber() << "," << kv.first.GetPointIndex() << " ";
  return o.str();
}

// Modus "L" (mut2): OLCTriangleValidator::IsIntegral direkt (schnelle Vorpruefungen umgangen), L <3x(lon lat)>
static std::string run_isintegral(std::istringstream &in) {
  GeoPoint g[3];
  for (int i = 0; i < 3; ++i) { std::string lo, la; in >> lo >> la; g[i] = geo(hex_to_double(lo), hex_to_double(la)); }
  OLCTriangleValidator v(0);
  bool r = v.IsIntegral(g[0], g[1], g[2], 0, 0, [](const GeoPoint &, const GeoPoint &) { return 1u; },
                        [](const GeoPoint &p) { return p; });
  return r ? " L1" : " L0";
}

// Modus "L2" (w18): IsIntegral mit frei waehlbaren Schwellen, L2 <large> <shortest_max> <longest_max> <md> <3x(lon lat)>
static std::string run_isintegral2(std::istringstream &in) {
  unsigned large, sh, lo_, md;
  in >> large >> sh >> lo_ >> md;
  GeoPoint g[3];
  for (int i = 0; i < 3; ++i) { std::string lo, la; in >> lo >> la; g[i] = geo(hex_to_double(lo), hex_to_double(la)); }
  OLCTriangleValidator v(large);
  bool r = v.IsIntegral(g[0], g[1], g[2], sh, lo_, [md](const GeoPoint &, const GeoPoint &) { return md; },
                        [](const GeoPoint &p) { return p; });
  return r ? " L1" : " L0";
}

// Modus "B" (w21): eigenstaendiger TriangleContest (Basisklasse, TriangleKind::Base).
// B <predict> <handicap> <incremental> { P <Punkt> | S <exhaustiv> | PD <Punkt> | R | SI <0/1> }*  (hoechstens 100 Punkte, keine Ausduennung)
static std::string run_basetri(std::istringstream &in) {
  std::ostringstream o;
  unsigned pt, hc, inc; in >> pt >> hc >> inc;
  Trace tri({}, Trace::null_time, 256);
  tri.average_delta_time = std::chrono::duration<unsigned>(0); tri.average_delta_distance = 0;
  void *mem = std::calloc(1, sizeof(TriangleContest));
  TriangleContest &t = *new (mem) TriangleContest(tri, pt != 0);
  t.Reset();
  t.SetIncremental(inc != 0);
  t.SetHandicap(hc);
  auto dump = [&]() {
    o << " n=" << t.n_points << " cur=";
    if (t.solution.size() == 5) dump_sol(o, t.GetCurrentPath()); else o << "-";
    if (t.n_points >= 1) { o << "/"; dump_res(o, t.CalculateResult()); }
    o << " best="; dump_res(o, t.GetBestResult()); o << "/"; dump_sol(o, t.GetBestSolution());
  };
  std::string op;
  while (in >> op) {
    if (op == "P") { TracePoint p = make_tp(in); tri.push_back(p); }
    else if (op == "S") { unsigned ex; in >> ex; SolverResult r = t.Solve(ex != 0); o << " s" << (int)r; dump(); }
    else if (op == "PD") { TracePoint p = make_tp(in); bool r = t.SetPredicted(p); o << " pd" << (r ? 1 : 0); dump(); }
    else if (op == "R") { t.Reset(); o << " r"; dump(); }
    else if (op == "SI") { unsigned k; in >> k; t.SetIncremental(k != 0); o << " si"; }
    else { std::fprintf(stderr, "unbekannte Operation %s\n", op.c_str()); std::exit(2); }
  }
  t.~TriangleContest();
  std::free(mem);
  return o.str();
}

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream in(line);
    std::string mode; in >> mode;
    std::string res;
    if (mode == "Z") res = run_contest(in);
    else if (mode == "ZW") { unsigned w; in >> w; res = run_contest(in, w); }
    else if (mode == "T") res = run_retro(in);
    else if (mode == "M") res = run_misc(in);
    else if (mode == "E") res = run_edgeorder(in);
    else if (mode == "L") res = run_isintegral(in);
    else if (mode == "L2") res = run_isintegral2(in);
    else if (mode == "B") res = run_basetri(in);
    std::cout << res << "\n";
  }
  return 0;
}
