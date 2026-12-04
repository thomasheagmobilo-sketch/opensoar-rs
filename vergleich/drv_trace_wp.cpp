// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber für engine_trace_wp: ruft das ORIGINAL-C++ (Waypoints, RadioFrequency, Runway, Trace).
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
#define private public
#define protected public
#include "util/RadixTree.hpp"
#include "util/QuadTree.hxx"
#undef private
#undef protected
#include "Engine/Waypoint/Waypoint.hpp"
#include "RadioFrequency.hpp"
#include "Geo/Flat/TaskProjection.hpp"
#include "util/Serial.hpp"
#include "util/StaticString.hxx"
#include "util/StringAPI.hxx"
#include "util/StringParser.hxx"
#include <boost/intrusive/list.hpp>
#include <boost/intrusive/set.hpp>
#include "util/NonCopyable.hpp"
#include "util/Sanitizer.hxx"
#include "util/SliceAllocator.hxx"
#include "time/Stamp.hpp"
#include "Engine/Trace/Point.hpp"
#include "Engine/Trace/Vector.hpp"
#include "Engine/Waypoint/Runway.hpp"
#define class struct
#define private public
#define protected public
#include "Engine/Waypoint/Waypoints.hpp"
#include "Engine/Trace/Trace.hpp"
#undef class
#include "Engine/Task/Unordered/AbortTask.hpp"
#include "Engine/Task/Unordered/AbortIntersectionTest.hpp"
#include "Engine/Task/Unordered/AlternateTask.hpp"
#include "Engine/Task/Unordered/GotoTask.hpp"
#include "Engine/Task/TaskBehaviour.hpp"
#include "Engine/Task/Stats/TaskStats.hpp"
#include "Engine/Task/Stats/ElementStat.hpp"
#include "Engine/Task/Stats/DistanceStat.hpp"
#include "Engine/Task/Stats/StartStats.hpp"
#include "Engine/Task/Points/TaskWaypoint.hpp"
#include "Engine/Task/Solvers/TaskSolution.hpp"
#include "Engine/GlideSolvers/GlidePolar.hpp"
#include "Engine/GlideSolvers/GlideResult.hpp"
#include "Engine/Navigation/Aircraft.hpp"
#include "Geo/GeoVector.hpp"

static double hex_to_double(const std::string &s) {
  uint64_t u = std::stoull(s, nullptr, 16);
  double d; std::memcpy(&d, &u, 8); return d;
}
static std::string d2h(double d) {
  uint64_t u; std::memcpy(&u, &d, 8);
  char b[24]; std::snprintf(b, sizeof b, "%016llx", (unsigned long long)u); return b;
}
// "x" + Hex der Bytes ("x" allein = leer)
static std::string unhex(const std::string &s) {
  std::string r;
  for (size_t i = 1; i + 1 < s.size() + 1 && i + 2 <= s.size(); i += 2)
    r.push_back((char)std::stoi(s.substr(i, 2), nullptr, 16));
  return r;
}
static std::string tohex(const std::string &s) {
  std::string r = "x"; char b[4];
  for (unsigned char c : s) { std::snprintf(b, sizeof b, "%02x", c); r += b; }
  return r;
}

static GeoPoint geo(double lon, double lat) {
  return GeoPoint(Angle::Degrees(lon), Angle::Degrees(lat));
}
static std::string idstr(const WaypointPtr &p) { return p ? std::to_string(p->id) : "-"; }

static Waypoint make_wp(std::istringstream &in) {
  std::string a[10];
  for (auto &x : a) in >> x;
  Waypoint w(geo(hex_to_double(a[0]), hex_to_double(a[1])));
  w.elevation = hex_to_double(a[2]);
  w.has_elevation = std::stoi(a[3]) != 0;
  w.type = (Waypoint::Type)std::stoi(a[4]);
  w.origin = (WaypointOrigin)std::stoi(a[5]);
  w.name = unhex(a[6]);
  w.shortname = unhex(a[7]);
  int f = std::stoi(a[8]);
  w.flags.turn_point = f & 1; w.flags.home = f & 2; w.flags.start_point = f & 4;
  w.flags.finish_point = f & 8; w.flags.watched = f & 16;
  w.original_id = (unsigned)std::stoul(a[9]);
  w.id = 0;
  w.flat_location = FlatGeoPoint(0, 0);
  return w;
}

static bool proj_valid(const Waypoints &w) { return w.task_projection.IsValid(); }

static std::string run_waypoints(std::istringstream &in) {
  Waypoints wps;
  std::ostringstream out;
  std::string op;
  while (in >> op) {
    if (op == "A") {
      Waypoint w = make_wp(in);
      auto p = wps.Append(std::move(w));
      out << " a" << p->id;
    } else if (op == "O") {
      wps.Optimise();
      out << " o" << wps.size() << (wps.waypoint_tree.HaveBounds() ? "b" : "n");
    } else if (op == "N") {
      std::string n; in >> n;
      out << " n" << idstr(wps.LookupName(unhex(n)));
    } else if (op == "V") {
      std::string n; in >> n;
      out << " v";
      bool any = false;
      wps.VisitNamePrefix(unhex(n), [&](const WaypointPtr &p) { out << (any ? "," : "") << p->id; any = true; });
      if (!any) out << "-";
    } else if (op == "G" || op == "L" || op == "R" || op == "K") {
      std::string a, b, c; in >> a >> b >> c;
      GeoPoint loc = geo(hex_to_double(a), hex_to_double(b));
      double range = hex_to_double(c);
      if (!wps.IsEmpty() && !proj_valid(wps)) { out << " " << (char)(op[0] + 32) << "skip"; continue; }
      out << " " << (char)(op[0] + 32);
      if (op == "G") out << idstr(wps.GetNearest(loc, range));
      else if (op == "L") out << idstr(wps.GetNearestLandable(loc, range));
      else if (op == "K") out << idstr(wps.LookupLocation(loc, range));
      else {
        bool any = false;
        wps.VisitWithinRange(loc, range, [&](const WaypointPtr &p) { out << (any ? "," : "") << p->id; any = true; });
        if (!any) out << "-";
      }
    } else if (op == "I") {
      unsigned id; in >> id;
      out << " i" << idstr(wps.LookupId(id));
    } else if (op == "H") {
      unsigned id; in >> id;
      out << " h" << (wps.SetHome(id) ? 1 : 0);
    } else if (op == "F") {
      out << " f" << idstr(wps.FindHome()) << "/" << idstr(wps.GetHome());
    } else if (op == "S") {
      std::string n; unsigned ml; in >> n >> ml;
      char buf[64];
      char *r = wps.SuggestNamePrefix(unhex(n), buf, ml);
      out << " s" << (r ? tohex(std::string(r)) : "-");
    } else if (op == "C") {
      Waypoint w = make_wp(in);
      WaypointPtr np(new Waypoint(std::move(w)));
      auto r = wps.CheckExistsOrAppend(np);
      out << " c" << r->id << (r == np ? "n" : "o");
    } else if (op == "ZA") {  // cova: CheckExistsOrAppend, vollstaendiger Feldabgleich des Ergebnisses
      Waypoint w = make_wp(in);
      WaypointPtr np(new Waypoint(std::move(w)));
      auto r = wps.CheckExistsOrAppend(np);
      out << " z" << r->id << (r == np ? "n" : "o") << ":" << wps.size() << ":" << (unsigned)r->type << ":" << d2h(r->elevation)
          << ":" << r->has_elevation << ":" << tohex(r->name) << ":" << tohex(r->shortname) << ":" << r->original_id
          << ":" << r->flags.turn_point << r->flags.home << r->flags.start_point << r->flags.finish_point << r->flags.watched
          << ":" << d2h(r->location.longitude.Native()) << ":" << d2h(r->location.latitude.Native());
    } else if (op == "T") {
      std::string a, b, c; in >> a >> b >> c;
      GeoPoint loc = geo(hex_to_double(a), hex_to_double(b));
      double alt = hex_to_double(c);
      auto old = wps.LookupName("(takeoff)");
      if (!wps.IsEmpty() && !proj_valid(wps)) { out << " tskip"; continue; }
      if (old && !wps.waypoint_tree.HaveBounds()) { out << " tskip"; continue; }
      wps.AddTakeoffPoint(loc, alt);
      out << " t" << wps.size();
    } else if (op == "E") {
      unsigned id; in >> id;
      auto p = wps.LookupId(id);
      if (!p) { out << " enone"; continue; }
      if (!wps.waypoint_tree.HaveBounds()) { out << " eskip"; continue; }
      wps.Erase(std::move(p));
      out << " e" << wps.size();
    } else if (op == "X") {
      unsigned id; in >> id;
      Waypoint r = make_wp(in);
      auto p = wps.LookupId(id);
      if (!p) { out << " xnone"; continue; }
      if (!wps.waypoint_tree.HaveBounds()) { out << " xskip"; continue; }
      r.Project(wps.task_projection);
      Waypoints::WaypointTree::Point pt(r.flat_location.x, r.flat_location.y);
      if (!wps.waypoint_tree.IsWithinBounds(pt)) { out << " xskip"; continue; }
      wps.Replace(p, std::move(r));
      out << " x" << wps.size() << ":" << p->id;
    } else if (op == "D") {
      wps.EraseUserMarkers();
      out << " d" << wps.size();
    } else if (op == "Y") {  // RadioFrequency (Clear/Offset/Convert/Parse/Format)
      unsigned khz; int off; std::string m, t; in >> khz >> off >> m >> t;
      char buf[32];
      auto fmt = [&](RadioFrequency r) { const char *p = r.Format(buf, sizeof(buf)); out << ":" << (p ? p : "-"); };
      auto f = RadioFrequency::FromKiloHertz(khz);
      out << " y" << f.IsDefined(); fmt(f);
      if (f.IsDefined()) { f.OffsetKiloHertz(off); fmt(f); }
      fmt(RadioFrequency::Convert(hex_to_double(m)));
      auto g = RadioFrequency::Parse(unhex(t)); fmt(g);
      g.Clear(); out << ":" << g.IsDefined(); fmt(g);
      fmt(RadioFrequency::FromMegaKiloHertz(khz / 1000, khz % 1000));
    } else if (op == "PW") {  // cova: Waypoint-Praedikate/Getter
      unsigned id, id2; int fx, fy; in >> id >> id2 >> fx >> fy;
      auto p = wps.LookupId(id);
      auto q = wps.LookupId(id2);
      if (!p) { out << " pwnone"; continue; }
      out << " pw" << p->IsAirport() << p->IsTurnpoint() << p->IsStartpoint() << p->IsFinishpoint()
          << ":" << d2h(p->GetElevationOrZero()) << ":" << (p->flat_location_initialised ? 1 : 0);
      if (p->flat_location_initialised) out << ":" << p->FlatDistanceTo(FlatGeoPoint(fx, fy));
      if (q) out << ":" << ((*p == *q) ? 1 : 0);
    } else if (op == "RW") {  // cova: Runway
      unsigned n; in >> n;
      Runway rw = Runway::Null();
      out << " rw";
      for (unsigned k = 0; k < n; ++k) {
        int o; std::string a; in >> o >> a;
        if (o == 0) rw.Clear();
        else if (o == 1) rw.ClearDirection();
        else if (o == 2) rw.SetDirection(Angle::Degrees(hex_to_double(a)));
        else if (o == 3) rw.SetDirectionDegrees((unsigned)std::stoul(a));
        else rw.SetLength((unsigned)std::stoul(a));
        out << ":" << rw.IsDirectionDefined() << rw.IsLengthDefined();
        if (rw.IsDirectionDefined())
          out << "," << d2h(rw.GetDirection().Native()) << "," << rw.GetDirectionDegrees() << "," << rw.GetDirectionName();
        if (rw.IsLengthDefined()) out << "," << rw.GetLength();
      }
    } else if (op == "TP") {  // cova: TracePoint aus AircraftState
      std::string a[7]; for (auto &x : a) in >> x;
      AircraftState s1{}, s2{};
      s1.time = TimeStamp{FloatDuration{hex_to_double(a[0])}};
      s1.location = GeoPoint(Angle::Native(hex_to_double(a[2])), Angle::Native(hex_to_double(a[1])));
      s1.altitude = hex_to_double(a[3]);
      s1.altitude_agl = hex_to_double(a[4]);
      s1.netto_vario = hex_to_double(a[5]);
      s2 = s1;
      s2.time = TimeStamp{FloatDuration{hex_to_double(a[0]) + hex_to_double(a[6])}};
      TracePoint t1(s1), t2(s2);
      out << " tp" << t1.IsDefined() << t1.GetTime().count() << "," << d2h(t1.GetAltitude()) << "," << t1.GetIntegerAltitude()
          << "," << d2h(t1.GetVario()) << "," << d2h(t1.CalculateDrift(TimeStamp{FloatDuration{100000.0}}))
          << "," << t1.GetEngineNoiseLevel() << "," << t2.IsNewerThan(t1) << t1.IsOlderThan(t2)
          << "," << t2.DeltaTime(t1).count();
      TracePoint inv = TracePoint::Invalid();
      out << "," << inv.IsDefined();
      t1.Clear();
      out << "," << t1.IsDefined();
      TracePoint t3(s2);
      t3.SetInvalid();
      out << "," << t3.IsValid();
    } else if (op == "YP") {  // cova: RadioFrequency::Parse(StringParser)
      std::string t; in >> t;
      const std::string txt = unhex(t);
      StringParser<> sp(txt.c_str());
      RadioFrequency r = RadioFrequency::Parse(sp);
      out << " yp" << r.IsDefined() << ":" << (r.IsDefined() ? r.GetKiloHertz() : 0u) << ":" << tohex(std::string(sp.c_str()));
    } else if (op == "J") {  // GetSerial (Vergleich mit gemerktem Stand) und Create
      std::string a, b; in >> a >> b;
      static Serial sj;
      Waypoint cw = wps.Create(geo(hex_to_double(a), hex_to_double(b)));
      out << " j" << (wps.GetSerial() == sj ? 0 : 1) << (int)cw.origin << ":" << cw.original_id << ":" << d2h(cw.location.longitude.Native()) << ":" << d2h(cw.location.latitude.Native());
      sj = wps.GetSerial();
    } else if (op == "Z") {
      wps.Clear();
      out << " z";
    } else if (op == "W") {
      out << " w" << wps.size() << (wps.waypoint_tree.HaveBounds() ? "b" : "n") << ":";
      bool any = false;
      for (const auto &p : wps) {
        out << (any ? "," : "") << p->id;
        if (p->flat_location_initialised) out << "@" << p->flat_location.x << "_" << p->flat_location.y;
        out << "f" << (p->flags.home ? 1 : 0) << (p->flags.watched ? 1 : 0);
        any = true;
      }
      out << "|" << (wps.home ? wps.home->id : 0);
    }
  }
  return out.str();
}


// ---------------------------------------------------------------- Trace (Modus "Q")
static GeoPoint geo_of(double lon, double lat) {
  return GeoPoint(Angle::Degrees(lon), Angle::Degrees(lat));
}
static void dump_trace(const Trace &t, std::ostringstream &out, Serial &sa, Serial &sm) {
  out << " q" << t.size() << (t.GetAppendSerial() == sa ? "a0" : "a1")
      << (t.GetModifySerial() == sm ? "m0" : "m1");
  sa = t.GetAppendSerial(); sm = t.GetModifySerial();
  out << "|" << t.GetAverageDeltaDistance() << "," << t.GetAverageDeltaTime().count() << "|";
  bool any = false;
  for (const auto &td : t.chronological_list) {
    const TracePoint &p = td.point;
    out << (any ? ";" : "") << p.GetTime().count() << "," << p.GetFlatLocation().x << ","
        << p.GetFlatLocation().y << "," << d2h(p.GetAltitude()) << "," << d2h(p.GetVario())
        << "," << d2h(p.CalculateDrift(TimeStamp{FloatDuration{100000.0}})) << "," << td.elim_time.count() << "," << td.elim_distance
        << "," << td.delta_distance;
    any = true;
  }
  out << "|";
  any = false;
  for (const auto &td : t.delta_list) {
    out << (any ? "," : "") << td.point.GetTime().count();
    any = true;
  }
}
static std::string run_trace(std::istringstream &in) {
  std::ostringstream out;
  unsigned no_thin, max_time, max_size;
  in >> no_thin >> max_time >> max_size;
  const bool use_default_ctor = (no_thin == 0 && max_time == 4294967295u && max_size == 1000);
  Trace trace = use_default_ctor ? Trace()
      : Trace(std::chrono::duration<unsigned>(no_thin), std::chrono::duration<unsigned>(max_time), max_size);
  // Konstruktor des Originals lässt average_delta_* uninitialisiert (Lesen vor erstem Thin/clear wäre UB)
  trace.average_delta_time = std::chrono::duration<unsigned>(0);
  trace.average_delta_distance = 0;
  Serial sa, sm, pv_mod;
  TracePointerVector pv;
  bool pv_dirty = false;
  std::string op;
  while (in >> op) {
    if (op == "P") {
      unsigned t; std::string lo, la, al, va; unsigned dr;
      in >> t >> lo >> la >> al >> va >> dr;
      TracePoint p(geo_of(hex_to_double(lo), hex_to_double(la)), std::chrono::duration<unsigned>(t),
                   hex_to_double(al), hex_to_double(va), dr);
      trace.push_back(p);
      dump_trace(trace, out, sa, sm);
    } else if (op == "EE" || op == "EL") {
      std::string tv; in >> tv;
      double d = hex_to_double(tv);
      if (op == "EE") {
        trace.EraseEarlierThan(TimeStamp{FloatDuration{d}});
      } else {
        if (trace.empty() || (unsigned)d == 0) { out << " lskip"; continue; }
        trace.EraseLaterThan(TimeStamp{FloatDuration{d}});
        pv_dirty = true;
      }
      dump_trace(trace, out, sa, sm);
    } else if (op == "C") {
      trace.clear();
      dump_trace(trace, out, sa, sm);
    } else if (op == "GP") {
      TracePointVector v;
      trace.GetPoints(v);
      out << " gp";
      for (const auto &p : v) out << "," << p.GetTime().count();
    } else if (op == "GR") {
      unsigned mt; std::string lo, la, re; in >> mt >> lo >> la >> re;
      TracePointVector v;
      trace.GetPoints(v, std::chrono::duration<unsigned>(mt), geo_of(hex_to_double(lo), hex_to_double(la)),
                      hex_to_double(re));
      out << " gr";
      for (const auto &p : v) out << "," << p.GetTime().count();
    } else if (op == "SB") {  // cova: TracePointVector::ScanBounds
      TracePointVector v;
      trace.GetPoints(v);
      GeoBounds b = GeoBounds::Invalid();
      v.ScanBounds(b);
      out << " sb" << b.IsValid();
      if (b.IsValid()) out << "," << d2h(b.GetWest().Native()) << "," << d2h(b.GetEast().Native())
                           << "," << d2h(b.GetNorth().Native()) << "," << d2h(b.GetSouth().Native());
    } else if (op == "GQ") {
      trace.GetPoints(pv);
      pv_mod = trace.GetModifySerial(); pv_dirty = false;
      out << " gq";
      for (const auto *p : pv) out << "," << p->GetTime().count();
    } else if (op == "SY") {
      if (pv_dirty || !(pv_mod == trace.GetModifySerial())) pv.clear();
      bool ch = trace.SyncPoints(pv);
      pv_mod = trace.GetModifySerial(); pv_dirty = false;
      out << " sy" << (ch ? 1 : 0);
      for (const auto *p : pv) out << "," << p->GetTime().count();
    } else if (op == "PR") {
      std::string re; in >> re;
      if (trace.empty()) { out << " pskip"; continue; }
      out << " pr" << trace.ProjectRange(GeoPoint::Invalid(), hex_to_double(re));
    } else if (op == "RT") {  // cova
      unsigned t; in >> t;
      out << " rt" << trace.GetRecentTime(std::chrono::duration<unsigned>(t)).count();
    } else if (op == "ED") {  // cova: EraseDelta mit Schutzfenster (nur wenn genug entfernbare Punkte, sonst UB im Original)
      unsigned target, recent; in >> target >> recent;
      const auto rt = trace.GetRecentTime(std::chrono::duration<unsigned>(recent));
      unsigned removable = 0;
      for (const auto &td : trace.chronological_list)
        if (!td.IsEdge() && td.point.GetTime() < rt) ++removable;
      if (trace.size() > 2 && trace.size() > target && removable < trace.size() - target) { out << " edskip"; continue; }
      out << " ed" << (trace.EraseDelta(target, std::chrono::duration<unsigned>(recent)) ? 1 : 0);
      dump_trace(trace, out, sa, sm);
    } else if (op == "ES" || op == "EM") {  // cova: Erase*(Time)
      unsigned t; in >> t;
      if (op == "ES") out << " es" << (trace.EraseEarlierThan(std::chrono::duration<unsigned>(t)) ? 1 : 0);
      else {
        if (trace.empty() || t == 0) { out << " mskip"; continue; }
        trace.EraseLaterThan(std::chrono::duration<unsigned>(t));
        pv_dirty = true;
        out << " em";
      }
      dump_trace(trace, out, sa, sm);
    } else if (op == "GG") {  // cova: Getter
      unsigned nt; in >> nt;
      out << " gg" << trace.GetMaxSize() << "," << trace.no_thin_time.count() << "," << (trace.GetProjection().IsValid() ? 1 : 0)
          << "," << trace.CalcAverageDeltaDistance(std::chrono::duration<unsigned>(nt)) << ","
          << trace.CalcAverageDeltaTime(std::chrono::duration<unsigned>(nt)).count();
    } else if (op == "FB") {
      if (trace.empty()) { out << " fskip"; continue; }
      out << " fb" << trace.front().GetTime().count() << "," << trace.back().GetTime().count();
    }
  }
  return out.str();
}

/* ---- W4B2: Abbruch-/Ziel-/Ausweichaufgabe ueber echte Waypoints ---- */
static std::string hx(double d) { return d2h(d); }
static void u_gr(std::ostringstream &o, GlideResult r) {
  if (!r.IsDefined()) {
    r.head_wind = 0; r.v_opt = 0; r.min_arrival_altitude = 0;
    r.vector = GeoVector::Invalid();
    r.pure_glide_min_arrival_altitude = 0; r.pure_glide_height = 0;
    r.pure_glide_altitude_difference = 0;
    r.cruise_track_bearing = Angle::Zero();
    r.effective_wind_angle = Angle::Zero();
    r.height_climb = 0; r.height_glide = 0;
    r.time_elapsed = {}; r.time_virtual = {};
    r.altitude_difference = 0; r.effective_wind_speed = 0;
  } else if (!r.IsOk()) {
    r.cruise_track_bearing = Angle::Zero();
    r.time_virtual = {};
    r.pure_glide_height = 0; r.height_climb = 0; r.height_glide = 0;
    r.time_elapsed = {}; r.pure_glide_altitude_difference = 0;
    r.head_wind = 0; r.v_opt = 0;
  } else {
    r.cruise_track_bearing = Angle::Zero();
    r.time_virtual = {};
  }
  o << " " << (r.IsOk() ? 1 : 0) << " " << (unsigned)r.validity
    << " " << hx(r.v_opt) << " " << hx(r.vector.distance) << " " << hx(r.vector.bearing.Native())
    << " " << hx(r.time_elapsed.count()) << " " << hx(r.time_virtual.count())
    << " " << hx(r.height_climb) << " " << hx(r.height_glide)
    << " " << hx(r.altitude_difference)   /* start_altitude: nur Debug-Bau (#ifndef NDEBUG), Release hat das Feld nicht */
    << " " << hx(r.min_arrival_altitude) << " " << hx(r.pure_glide_height)
    << " " << hx(r.head_wind);
}
static void u_gv(std::ostringstream &o, const GeoVector &v) {
  o << " " << hx(v.distance) << " " << hx(v.bearing.Native());
}
static void u_gp(std::ostringstream &o, const GeoPoint &p) {
  o << " " << hx(p.longitude.Native()) << " " << hx(p.latitude.Native());
}
static void u_ds(std::ostringstream &o, const DistanceStat &d) {
  o << " " << hx(d.distance) << " " << hx(d.speed) << " " << hx(d.speed_incremental);
}
static void u_es(std::ostringstream &o, const ElementStat &e) {
  u_gp(o, e.location_remaining); u_gv(o, e.vector_remaining); u_gv(o, e.next_leg_vector);
  o << " " << hx(e.time_started.ToDuration().count()) << " " << hx(e.time_elapsed.count())
    << " " << hx(e.time_remaining_now.count()) << " " << hx(e.time_remaining_start.count())
    << " " << hx(e.time_planned.count()) << " " << hx(e.gradient);
  u_ds(o, e.remaining_effective); u_ds(o, e.remaining); u_ds(o, e.planned);
  u_ds(o, e.travelled); u_ds(o, e.pirker);
  u_gr(o, e.solution_planned); u_gr(o, e.solution_travelled);
  u_gr(o, e.solution_remaining); u_gr(o, e.solution_mc0);
}
static void u_stats(std::ostringstream &o, const TaskStats &s) {
  o << " " << s.active_index << " " << s.task_valid << s.has_targets << s.is_mat
    << s.has_optional_starts << s.task_finished << s.inside_oz << s.need_to_arm
    << s.flight_mode_final_glide;
  o << " " << hx(s.glide_required) << " " << hx(s.cruise_efficiency) << " " << hx(s.effective_mc)
    << " " << hx(s.mc_best) << " " << hx(s.distance_nominal) << " " << hx(s.distance_max_total)
    << " " << hx(s.distance_max) << " " << hx(s.distance_min) << " " << hx(s.distance_scored)
    << " " << hx(s.inst_speed_slow) << " " << hx(s.inst_speed_fast);
  u_es(o, s.total); u_es(o, s.current_leg);
  const bool started = s.start.HasStarted();   /* Reset() setzt nur time, Rest uninitialisiert */
  o << " " << hx(s.start.time.ToDuration().count()) << " " << hx(started ? s.start.altitude : 0.0)
    << " " << hx(started ? s.start.ground_speed : 0.0);
}
static unsigned u_id(const WaypointPtr &w) { return w->id; }

struct UTestIntersection final : public AbortIntersectionTest {
  double thr;
  explicit UTestIntersection(double t) : thr(t) {}
  bool Intersects(const AGeoPoint &d) const noexcept override { return d.altitude < thr; }
};

static std::string run_unordered(std::istringstream &in) {
  std::ostringstream out;
  auto nx = [&]() { std::string s; in >> s; return s; };
  auto nd = [&]() { return hex_to_double(nx()); };
  const double mc = nd(), bugs = nd(), ballast = nd();
  GlidePolar gp(0, bugs, ballast);
  gp.SetMC(mc);
  TaskBehaviour tb;
  tb.SetDefaults();
  Waypoints wps;
  const unsigned nwp = (unsigned)std::stoul(nx());
  for (unsigned i = 0; i < nwp; ++i) {
    Waypoint w = make_wp(in);
    wps.Append(std::move(w));
  }
  wps.Optimise();
  const unsigned home = (unsigned)std::stoul(nx());
  if (home > 0) wps.SetHome(home);

  AircraftState now{}, last{};
  bool have_state = false;
  std::unique_ptr<AbstractTask> task;
  AbortTask *abort = nullptr;
  AlternateTask *alt = nullptr;
  GotoTask *go = nullptr;
  UTestIntersection *isect = nullptr;
  std::string op;
  while (in >> op) {
    if (op == "ST") {
      AircraftState s{};
      s.time = TimeStamp{FloatDuration{nd()}};
      const double lon = nd(), lat = nd();
      s.location = GeoPoint(Angle::Degrees(lon), Angle::Degrees(lat));
      s.altitude = nd();
      s.ground_speed = nd();
      s.true_airspeed = s.ground_speed;
      s.track = Angle::Native(nd());
      const double wb = nd(), wn = nd();
      s.wind = SpeedVector(Angle::Native(wb), wn);
      s.flying = std::stoi(nx()) != 0;
      last = have_state ? now : s;
      now = s;
      have_state = true;
    } else if (op == "AA" || op == "LA" || op == "GA") {
      const bool act = std::stoi(nx()) != 0;
      abort = nullptr; alt = nullptr; go = nullptr;
      if (op == "AA") { abort = new AbortTask(tb, wps); task.reset(abort); }
      else if (op == "LA") { alt = new AlternateTask(tb, wps); abort = alt; task.reset(alt); }
      else { go = new GotoTask(tb, wps); task.reset(go); }
      if (abort) { abort->SetActive(act); if (isect) abort->SetIntersectionTest(isect); }
      task->Reset();
      out << " c" << op;
    } else if (op == "AI") {
      const double thr = nd();
      delete isect;
      isect = new UTestIntersection(thr);
      if (abort) abort->SetIntersectionTest(isect);
    } else if (op == "UP" && task && have_state) {
      const bool r = task->Update(now, last, gp);
      out << " u" << (r ? 1 : 0);
      u_stats(out, task->GetStats());
    } else if (op == "RP" && task && have_state) {
      if (go && go->TaskSize() == 0) { out << " rg0"; continue; }   /* ohne Ziel: Original dereferenziert nullptr (UB) */
      unsigned errmask = 0;
      { const auto es = task->CheckTask();
        for (unsigned k = 0; k < (unsigned)TaskValidationErrorType::COUNT; ++k)
          if (es.Contains((TaskValidationErrorType)k)) errmask |= 1u << k; }
      out << " r" << errmask << " " << task->GetActiveTaskPointIndex();
      double best = 0;
      const bool okb = task->CalcBestMC(now, gp, best);
      out << " " << (okb ? 1 : 0) << " " << hx(best);
      out << " " << hx(task->CalcRequiredGlide(now, gp));
      out << " " << hx(task->ScanDistanceNominal());
      out << " " << hx(task->ScanDistanceRemaining(now.location));
      out << " " << hx(task->CalcGradient(now));
      GlideResult tot, leg;
      tot.Reset(); leg.Reset();
      task->GlideSolutionRemaining(now, gp, tot, leg);
      u_gr(out, tot); u_gr(out, leg);
      if (abort) {
        out << " n" << abort->TaskSize() << " h" << (abort->GetHome() ? (int)abort->GetHome()->id : -1);
        u_gv(out, abort->GetHomeVector(now));
        out << " rl" << (abort->HasReachableLandable() ? 1 : 0);
        for (unsigned i = 0; i < abort->TaskSize(); ++i) {
          out << " w" << u_id(abort->GetAlternate(i).GetWaypointPtr());
          u_gr(out, abort->task_points[i].solution);
        }
      }
      if (alt) {
        out << " a" << alt->GetAlternates().size();
        for (const auto &p : alt->GetAlternates()) {
          out << " w" << u_id(p.waypoint);
          u_gr(out, p.solution);
        }
      }
      if (go) out << " g" << go->TaskSize();
    } else if (op == "AS" && task) {
      const unsigned idx = (unsigned)std::stoul(nx());
      task->SetActiveTaskPoint(idx);
      out << " s" << task->GetActiveTaskPointIndex();
    } else if (op == "AR" && task) {
      task->Reset();
      out << " z";
    } else if (op == "GD" && go) {
      const unsigned id = (unsigned)std::stoul(nx());
      WaypointPtr w = wps.LookupId(id);
      out << " d" << (w ? (go->DoGoto(std::move(w)) ? 1 : 0) : 2);
    } else if (op == "GT" && go) {
      const double lon = nd(), lat = nd(), ta = nd();
      out << " t" << (go->TakeoffAutotask(GeoPoint(Angle::Degrees(lon), Angle::Degrees(lat)), ta) ? 1 : 0);
      if (go->TaskSize() > 0) { const Waypoint &tw = static_cast<TaskWaypoint *>(go->GetActiveTaskPoint())->GetWaypoint();   /* id des erzeugten Starts ist uninitialisiert */
        out << "w" << hx(tw.elevation) << ":" << hx(tw.location.longitude.Native()) << ":" << (unsigned)tw.type << ":" << tw.name; }
    } else if (op == "LD" && alt) {
      const double lon = nd(), lat = nd();
      alt->SetTaskDestination(GeoPoint(Angle::Degrees(lon), Angle::Degrees(lat)));
    } else if (op == "TB") {
      /* TaskBehaviour: goto_nonlandable */
      const bool g = std::stoi(nx()) != 0;
      tb.goto_nonlandable = g;
      if (task) {
        if (go) go->SetTaskBehaviour(tb);
        else if (abort) abort->SetTaskBehaviour(tb);
      }
    }
  }
  delete isect;
  return out.str();
}


/* ---- cova: QuadTree und RadixTree direkt ---- */
struct KItem { int x, y, id; };
struct KAcc {
  int GetX(const KItem &v) const noexcept { return v.x; }
  int GetY(const KItem &v) const noexcept { return v.y; }
};
using KT = QuadTree<KItem, KAcc>;
static void k_dump(KT &t, std::ostringstream &o) {
  o << " z" << t.size() << (t.IsEmpty() ? "e" : "n") << (t.HaveBounds() ? "b" : "u") << (t.IsFlat() ? "f" : "s");
  if (t.HaveBounds())
    o << "[" << t.bounds.left << "," << t.bounds.top << "," << t.bounds.right << "," << t.bounds.bottom << "]";
  o << "|";
  const KT &ct = t;
  bool any = false;
  for (auto it = ct.begin(); it != ct.end(); ++it) {
    o << (any ? ";" : "") << it->id << "@" << it->x << "_" << it->y;
    any = true;
  }
}
static KT::const_iterator k_find(const KT &t, int id) {
  auto it = t.begin();
  for (; it != t.end(); ++it) if (it->id == id) break;
  return it;
}
static std::string run_quad(std::istringstream &in) {
  KT t;
  std::ostringstream o;
  std::string op;
  auto ni = [&]() { int v; in >> v; return v; };
  while (in >> op) {
    if (op == "q" || op == "s" || op == "d" || op == "a" || op == "n") {
      KItem v{ni(), ni(), ni()};
      if (op == "q") {
        if (t.IsFlat() && !t.HaveBounds()) o << " q" << t.AddQuick(v).id; else { o << " qs"; continue; }
      } else if (op == "s") {
        if (t.IsFlat()) o << " s" << t.AddScan(v).id; else { o << " ss"; continue; }
      } else if (op == "d") {
        if (t.HaveBounds() && t.IsWithinBounds(v)) o << " d" << t.AddDeep(v).id; else { o << " ds"; continue; }
      } else if (op == "a") {
        o << " a" << t.Add(v).id;
      } else {
        t.insert(v); o << " n";
      }
    } else if (op == "I") {
      KItem v{ni(), ni(), ni()};
      o << " I" << t.IsWithinBounds(KT::Point(v.x, v.y)) << t.IsWithinBounds(v) << t.IsWithinKnownBounds(v);
      continue;
    } else if (op == "B") {
      int l = ni(), tp = ni(), r = ni(), b = ni();
      if (!t.HaveBounds() && t.IsEmpty() && l != r && tp != b) { t.SetBounds(KT::Rectangle(l, tp, r, b)); o << " B"; }
      else { o << " Bs"; continue; }
    } else if (op == "b") {
      if (t.IsFlat()) { t.ClearBounds(); o << " b"; } else { o << " bs"; continue; }
    } else if (op == "S") {
      if (t.IsFlat()) o << " S" << t.ScanBounds(); else { o << " Ss"; continue; }
    } else if (op == "F") { t.Flatten(); o << " F";
    } else if (op == "O") { t.Optimise(); o << " O";
    } else if (op == "C") { t.Clear(); o << " C";
    } else if (op == "c") { t.clear(); o << " c";
    } else if (op == "E") {
      int m = ni(), r = ni();
      t.EraseIf([m, r](const KItem &v) { return (v.id % m) == r; }); o << " E";
    } else if (op == "X") {
      int id = ni();
      auto it = k_find(t, id);
      if (it == t.end()) { o << " X0"; continue; }
      t.erase(it); o << " X1";
    } else if (op == "P") {
      int id = ni();
      auto it = k_find(t, id);
      if (it == t.end() || !t.IsWithinKnownBounds(*it)) { o << " P-"; continue; }
      auto fp = t.FindPointer(&*it);
      o << " P" << (fp == it ? 1 : 0) << fp->id;
      continue;
    } else if (op == "R") {
      int id = ni(); KItem nv{ni(), ni(), ni()};
      auto it = k_find(t, id);
      if (it == t.end() || (t.HaveBounds() && !t.IsWithinBounds(nv))) { o << " R0"; continue; }
      t.Replace(it, nv); o << " R1";
    } else if (op == "N" || op == "M") {
      int x = ni(), y = ni(); unsigned r = (unsigned)ni();
      int m = 0, k = 0;
      if (op == "M") { m = ni(); k = ni(); }
      auto res = (op == "N") ? t.FindNearest(KT::Point(x, y), r)
                             : t.FindNearestIf(KT::Point(x, y), r, [m, k](const KItem &v) { return (v.id % m) == k; });
      o << " " << op << (res.first == t.end() ? -1 : res.first->id) << "," << res.second;
      continue;
    } else if (op == "V") {
      int x = ni(), y = ni(); unsigned r = (unsigned)ni();
      o << " V";
      auto vis = [&o](const KItem &v) { o << v.id << ","; };
      t.VisitWithinRange(KT::Point(x, y), r, vis);
      continue;
    }
    k_dump(t, o);
  }
  return o.str();
}
static std::string run_radix(std::istringstream &in) {
  RadixTree<int> t;
  std::ostringstream o;
  std::string op;
  auto key = [&]() { std::string k; in >> k; return k == "-" ? std::string() : k; };
  auto ni = [&]() { int v; in >> v; return v; };
  const int dflt = -1;
  while (in >> op) {
    const RadixTree<int> &ct = t;
    if (op == "a") { auto k = key(); t.Add(k.c_str(), ni()); o << " a";
    } else if (op == "r") { auto k = key(); t.Remove(k.c_str()); o << " r";
    } else if (op == "v") { auto k = key(); int v = ni(); o << " v" << (t.Remove(k.c_str(), v) ? 1 : 0);
    } else if (op == "g") { auto k = key(); o << " g" << ct.Get(k.c_str(), dflt);
    } else if (op == "i") { auto k = key(); int m = ni(); o << " i" << ct.GetIf(k.c_str(), dflt, [m](const int &x) { return (x % m) == 0; });
    } else if (op == "s") {
      auto k = key(); size_t mx = (size_t)ni();
      char buf[64];
      char *r = ct.Suggest(k.c_str(), buf, mx);
      o << " s" << (r ? std::string(r) : std::string("!"));
    } else if (op == "A") { o << " A"; auto vis = [&o](const int &v) { o << v << ","; }; ct.VisitAll(vis);
    } else if (op == "P") { o << " P"; auto vis = [&o](const char *k, const int &v) { o << k << ":" << v << ","; }; ct.VisitAllPairs(vis);
    } else if (op == "F") { auto k = key(); o << " F"; auto vis = [&o](const int &v) { o << v << ","; }; ct.VisitPrefix(k.c_str(), vis);
    } else if (op == "C") { t.Clear(); o << " C";
    }
  }
  return o.str();
}

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream in(line);
    std::string mode; in >> mode;
    std::string res;
    if (mode == "W") res = run_waypoints(in);
    else if (mode == "Q") res = run_trace(in);
    else if (mode == "U") res = run_unordered(in);
    else if (mode == "K") res = run_quad(in);
    else if (mode == "X") res = run_radix(in);
    std::cout << res << "\n";
  }
}
