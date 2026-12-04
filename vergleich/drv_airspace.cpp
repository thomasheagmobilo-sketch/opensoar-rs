// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// drv_airspace.cpp: Treiber fuer das ORIGINAL-C++ (Engine/Airspace/*), Gegenstueck zu engine_airspace/src/bin/drv_airspace.rs.
// Eingabe/Ausgabe: je Zeile ein Befehl, Gleitkommazahlen als 16-stellige Hex-Strings der Bits.

#include <algorithm>
#include <array>
#include <cassert>
#include <chrono>
#include <cmath>
#include <compare>
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <functional>
#include <iostream>
#include <iterator>
#include <limits>
#include <map>
#include <memory>
#include <optional>
#include <queue>
#include <sstream>
#include <span>
#include <stdexcept>
#include <string>
#include <type_traits>
#include <utility>
#include <vector>
#include <boost/geometry/geometry.hpp>
#include <boost/geometry/index/rtree.hpp>
#include <boost/geometry/index/predicates.hpp>
#define private public
#define protected public
#include "Engine/Airspace/Airspaces.hpp"
#include "Engine/Airspace/AbstractAirspace.hpp"
#include "Engine/Airspace/AirspaceCircle.hpp"
#include "Engine/Airspace/AirspacePolygon.hpp"
#include "Engine/Airspace/AirspaceIntersectionVisitor.hpp"
#include "Engine/Airspace/AirspaceIntersectSort.hpp"
#include "Engine/Airspace/AirspaceInterceptSolution.hpp"
#include "Engine/Airspace/AirspaceSorter.hpp"
#include "Engine/Airspace/SoonestAirspace.hpp"
#include "Engine/Airspace/Predicate/AirspacePredicate.hpp"
#include "Engine/Airspace/Predicate/AirspacePredicateHeightRange.hpp"
#include "Engine/Airspace/Predicate/OutsideAirspacePredicate.hpp"
#include "Engine/GlideSolvers/GlidePolar.hpp"
#include "Engine/GlideSolvers/GlideResult.hpp"
#include "Engine/Util/AircraftStateFilter.hpp"
#include "Engine/Navigation/Aircraft.hpp"
#include "Atmosphere/Pressure.hpp"
#include "Geo/GeoPoint.hpp"
#include "Geo/GeoVector.hpp"
#include "Math/Angle.hpp"
#include "RadioFrequency.hpp"
#include "time/FloatDuration.hxx"
#include "Engine/Airspace/AirspaceAircraftPerformance.hpp"
#include "Engine/Airspace/AirspaceWarningManager.hpp"
#include "Engine/Airspace/AirspaceWarning.hpp"
#include "Engine/Airspace/AirspaceWarningConfig.hpp"
#include "Terrain/Height.hpp"
#include "Engine/Task/Stats/TaskStats.hpp"
#include "Engine/Task/Stats/ElementStat.hpp"
#include "../ref/terrain_stub/Terrain/RasterTerrain.hpp"
#undef protected
#undef private

static void D(double x) {
  uint64_t u;
  std::memcpy(&u, &x, 8);
  std::printf("%016llx", (unsigned long long)u);
}
static double H(const std::string &s) {
  uint64_t u = std::stoull(s, nullptr, 16);
  double x;
  std::memcpy(&x, &u, 8);
  return x;
}
static std::vector<std::string> t;
static size_t ti = 0;
static double N() { return H(t[ti++]); }
static int I() { return std::stoi(t[ti++]); }
static std::string S() { return t[ti++]; }
static void SP() { std::printf(" "); }
static void PI(long v) { std::printf("%ld", v); }
static void B(bool v) { std::printf("%d", v ? 1 : 0); }

static GeoPoint GP() {
  double lon = N();
  double lat = N();
  return GeoPoint(Angle::Native(lon), Angle::Native(lat));
}
static void OG(const GeoPoint &p) {
  D(p.longitude.Native());
  SP();
  D(p.latitude.Native());
}
static AircraftState ST() {
  AircraftState s{};
  s.location = GP();
  s.altitude = N();
  s.altitude_agl = N();
  s.working_band_fraction = N();
  return s;
}
struct PerfMirror { double vertical_tolerance, cruise_speed, cruise_descent, descent_rate, climb_rate, max_speed; };
static_assert(sizeof(AirspaceAircraftPerformance) == sizeof(PerfMirror), "Layout");
static AirspaceAircraftPerformance PERF() {
  AirspaceAircraftPerformance p{AirspaceAircraftPerformance::Simple{}};
  PerfMirror m;
  m.vertical_tolerance = N();
  m.cruise_speed = N();
  m.cruise_descent = N();
  m.descent_rate = N();
  m.climb_rate = N();
  m.max_speed = N();
  std::memcpy(&p, &m, sizeof m);
  return p;
}
static AirspaceAltitude ALT() {
  AirspaceAltitude a;
  a.reference = (AltitudeReference)I();
  a.altitude = N();
  a.flight_level = N();
  a.altitude_above_terrain = N();
  return a;
}
static AirspaceActivity ACT(int code) {
  AirspaceActivity a;
  if (code == 100) a.SetWeekdays();
  else if (code == 101) a.SetWeekend();
  else a = AirspaceActivity((int8_t)code);
  return a;
}

static std::unique_ptr<Airspaces> as_, slave;
static std::map<int, AirspacePtr> pool;
static std::map<const AbstractAirspace *, int> idof;

struct Peek : AbstractAirspace {
  static int Conv(const AbstractAirspace &a) { return (int)(a.*(&Peek::is_convex)); }
};

static int IDOF(const ConstAirspacePtr &p) { return idof.at(p.get()); }

static void IDS(const std::vector<Airspace> &v) {
  PI((long)v.size());
  for (const auto &i : v) {
    SP();
    PI(idof.at(&i.GetAirspace()));
  }
}
static std::vector<Airspace> collect(const Airspaces::const_iterator_range &r) {
  std::vector<Airspace> v;
  for (const auto &i : r) v.push_back(i);
  return v;
}

static void OVEC(const AirspaceIntersectionVector &v) {
  PI((long)v.size());
  for (const auto &i : v) {
    SP();
    OG(i.first);
    SP();
    OG(i.second);
  }
}
static void OSOL(const AirspaceInterceptSolution &s) {
  if (!s.IsValid()) {
    std::printf("0");
    return;
  }
  std::printf("1 ");
  OG(s.location);
  SP();
  D(s.distance);
  SP();
  D(s.altitude);
  SP();
  D(s.elapsed_time.count());
}

struct RecVisitor final : public AirspaceIntersectionVisitor {
  AircraftState state{};
  AirspaceAircraftPerformance perf{AirspaceAircraftPerformance::Simple{}};
  std::string out;
  int n = 0;
  void Visit(ConstAirspacePtr airspace) noexcept override {
    ++n;
    char buf[64];
    std::snprintf(buf, sizeof buf, " %d", idof.at(airspace.get()));
    out += buf;
    out += " ";
    out += std::to_string(intersections.size());
    for (const auto &i : intersections) {
      // Punkte als Hex
      auto hex = [&](double x) {
        uint64_t u;
        std::memcpy(&u, &x, 8);
        std::snprintf(buf, sizeof buf, " %016llx", (unsigned long long)u);
        out += buf;
      };
      hex(i.first.longitude.Native());
      hex(i.first.latitude.Native());
      hex(i.second.longitude.Native());
      hex(i.second.latitude.Native());
    }
    AirspaceInterceptSolution s = Intercept(*airspace, state, perf);
    if (!s.IsValid()) {
      out += " 0";
    } else {
      auto hex = [&](double x) {
        uint64_t u;
        std::memcpy(&u, &x, 8);
        std::snprintf(buf, sizeof buf, " %016llx", (unsigned long long)u);
        out += buf;
      };
      out += " 1";
      hex(s.location.longitude.Native());
      hex(s.location.latitude.Native());
      hex(s.distance);
      hex(s.altitude);
      hex(s.elapsed_time.count());
    }
  }
};

// Praedikate: kind 0 wahr, 1 Hoehenbereich, 2 ausserhalb, 3 Hoehenbereich+zwei Ausschluesse, 4 UND(Hoehenbereich, ausserhalb)
static AirspacePredicate PRED() {
  int kind = I();
  switch (kind) {
  case 1: {
    double a = N(), b = N();
    return WrapAirspacePredicate(AirspacePredicateHeightRange(a, b));
  }
  case 2: {
    GeoPoint p = GP();
    double alt = N();
    return WrapAirspacePredicate(OutsideAirspacePredicate(AGeoPoint(p, alt)));
  }
  case 3: {
    double a = N(), b = N();
    GeoPoint p1 = GP();
    double a1 = N();
    GeoPoint p2 = GP();
    double a2 = N();
    return WrapAirspacePredicate(AirspacePredicateHeightRangeExcludeTwo(a, b, AGeoPoint(p1, a1), AGeoPoint(p2, a2)));
  }
  case 4: {
    double a = N(), b = N();
    GeoPoint p = GP();
    double alt = N();
    return WrapAirspacePredicate(MakeAndPredicate(AirspacePredicateHeightRange(a, b),
                                                  OutsideAirspacePredicate(AGeoPoint(p, alt))));
  }
  default:
    return WrapAirspacePredicate(AirspacePredicateTrue);
  }
}

// ---- w5.2: Warnmanager / Leistungsmodell / Gelaende ----
static AircraftState FS() {
  AircraftState s{};
  s.location = GP();
  s.altitude = N();
  s.altitude_agl = N();
  s.working_band_fraction = N();
  s.time = TimeStamp{FloatDuration{N()}};
  s.ground_speed = N();
  s.track = Angle::Native(N());
  s.vario = N();
  return s;
}
static GlidePolar WPOLAR() {
  int inv = I();
  double mc = N(), bugs = N(), ballast = N();
  GlidePolar p(0, bugs, ballast);
  p.SetMC(mc);
  if (inv) p = GlidePolar::Invalid();
  return p;
}
static void PCFG(const AirspaceWarningConfig &c) {
  PI((long)c.warning_time.count()); SP(); B(c.repetitive_sound); SP(); PI((long)c.acknowledgement_time.count()); SP(); PI((long)c.altitude_warning_margin); SP();
  for (unsigned k = 0; k < AIRSPACECLASSCOUNT; ++k) B(c.class_warnings[k]);
}
static AirspaceWarningConfig WCFG() {
  AirspaceWarningConfig c{};
  c.warning_time = std::chrono::duration<unsigned>((unsigned)std::stoul(S()));
  c.repetitive_sound = I() != 0;
  c.acknowledgement_time = std::chrono::duration<unsigned>((unsigned)std::stoul(S()));
  c.altitude_warning_margin = (unsigned)std::stoul(S());
  std::string bits = S();
  for (unsigned k = 0; k < AIRSPACECLASSCOUNT; ++k) c.class_warnings[k] = bits[k] == '1';
  return c;
}
static GlideResult WGR() {
  GlideResult r{};
  r.validity = (GlideResult::Validity)I();
  r.time_elapsed = FloatDuration{N()};
  r.height_climb = N();
  r.height_glide = N();
  r.vector.distance = N();
  r.vector.bearing = Angle::Zero();
  return r;
}
// Zugriff auf das private Feld warnings (class ohne private:-Marke, #define greift nicht)
template <class Tag, typename Tag::type M> struct RobWarn { friend typename Tag::type robget(Tag) { return M; } };
struct WarnTag { using type = std::list<AirspaceWarning> AirspaceWarningManager::*; friend type robget(WarnTag); };
template struct RobWarn<WarnTag, &AirspaceWarningManager::warnings>;
static void WL(AirspaceWarningManager &m, bool changed, Serial s0) {
  B(changed);
  SP();
  B(s0 != m.GetSerial());
  SP();
  B(m.empty());
  SP();
  PI((long)m.size());
  for (const auto &w : m.*robget(WarnTag())) {
    SP();
    PI(idof.at(w.airspace.get()));
    SP();
    D(w.GetAirspace().GetBase().altitude);
    SP();
    PI((int)w.state);
    SP();
    PI((int)w.state_last);
    SP();
    OSOL(w.solution);
    SP();
    PI((long)w.acktime_warning.count());
    SP();
    PI((long)w.acktime_inside.count());
    SP();
    PI((long)w.debounce_time.count());
    SP();
    B(w.GetAckDay());
    SP();
    B(w.IsActive());
    SP();
    B(w.expired_last);
    SP();
    B(w.IsAckExpired());
    SP();
    B(w.IsWarning());
    SP();
    B(w.IsInside());
  }
  std::printf(" ;");
  for (const auto &kv : pool) {
    std::printf(" %d%d", m.IsActive(*kv.second) ? 1 : 0, m.GetAckDay(*kv.second) ? 1 : 0);
  }
}
static void PERFOUT(const AirspaceAircraftPerformance &p) {
  D(p.GetCruiseSpeed());
  SP();
  D(p.GetCruiseDescent());
  SP();
  D(p.GetDescentRate());
  SP();
  D(p.GetClimbRate());
  SP();
  D(p.GetMaxSpeed());
  SP();
  PerfMirror mm;
  std::memcpy(&mm, &p, sizeof mm);
  D(mm.vertical_tolerance);
}

static void common(const AirspacePtr &p, int id) {
  std::string name = S();
  int cls = I();
  int typ = I();
  AirspaceAltitude b = ALT();
  AirspaceAltitude tp = ALT();
  int days = I();
  p->SetProperties(std::move(name), (AirspaceClass)cls, (AirspaceClass)typ, b, tp);
  p->SetDays(ACT(days));
  pool[id] = p;
  idof[p.get()] = id;
  as_->Add(p);
}

int main() {
  as_ = std::make_unique<Airspaces>();
  slave = std::make_unique<Airspaces>();
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream is(line);
    std::string a;
    t.clear();
    ti = 0;
    while (is >> a) t.push_back(a);
    if (t.empty()) continue;
    std::string c = t[0];
    ti = 1;
    std::printf("%s ", c.c_str());

    if (c == "reset") {
      as_ = std::make_unique<Airspaces>();
      slave = std::make_unique<Airspaces>();
      pool.clear();
      idof.clear();
      std::printf("ok");
    } else if (c == "circle") {
      int id = I();
      GeoPoint loc = GP();
      double r = N();
      auto p = std::make_shared<AirspaceCircle>(loc, r);
      common(p, id);
      std::printf("ok");
    } else if (c == "poly") {
      int id = I();
      int convex = I();
      int n = I();
      std::vector<GeoPoint> pts;
      for (int k = 0; k < n; ++k) pts.push_back(GP());
      auto p = std::make_shared<AirspacePolygon>(pts);
      if (convex) p->MakeConvex();
      common(p, id);
      std::printf("ok");
    } else if (c == "optimise") {
      Serial s0 = as_->GetSerial();
      as_->Optimise();
      std::printf("size %u empty %d serial %d ids ", as_->GetSize(), (int)as_->IsEmpty(), (int)(s0 != as_->GetSerial()));
      IDS(collect(as_->QueryAll()));
    } else if (c == "qall") {
      IDS(collect(as_->QueryAll()));
    } else if (c == "qrange") {
      GeoPoint l = GP();
      double r = N();
      IDS(collect(as_->QueryWithinRange(l, r)));
    } else if (c == "qinside") {
      GeoPoint l = GP();
      IDS(collect(as_->QueryInside(l)));
    } else if (c == "qinsideac") {
      AircraftState s = ST();
      IDS(collect(as_->QueryInside(s)));
    } else if (c == "qint") {
      GeoPoint a1 = GP();
      GeoPoint b1 = GP();
      IDS(collect(as_->QueryIntersecting(a1, b1)));
    } else if (c == "vint") {
      GeoPoint a1 = GP();
      GeoPoint b1 = GP();
      int inc = I();
      RecVisitor v;
      v.state = ST();
      v.perf = PERF();
      as_->VisitIntersecting(a1, b1, inc != 0, v);
      std::printf("%d%s", v.n, v.out.c_str());
    } else if (c == "inside") {
      int id = I();
      GeoPoint l = GP();
      B(pool.at(id)->Inside(l));
    } else if (c == "insideac") {
      int id = I();
      AircraftState s = ST();
      B(pool.at(id)->Inside(s));
    } else if (c == "isect") {
      int id = I();
      GeoPoint a1 = GP();
      GeoPoint b1 = GP();
      OVEC(pool.at(id)->Intersects(a1, b1, as_->GetProjection()));
    } else if (c == "closest") {
      int id = I();
      GeoPoint l = GP();
      OG(pool.at(id)->ClosestPoint(l, as_->GetProjection()));
    } else if (c == "icept") {
      int id = I();
      AircraftState s = ST();
      AirspaceAircraftPerformance p = PERF();
      GeoPoint a1 = GP();
      GeoPoint b1 = GP();
      OSOL(pool.at(id)->Intercept(s, p, a1, b1));
    } else if (c == "iceptto") {
      int id = I();
      AircraftState s = ST();
      GeoPoint e = GP();
      AirspaceAircraftPerformance p = PERF();
      OSOL(pool.at(id)->Intercept(s, e, as_->GetProjection(), p));
    } else if (c == "clr") {
      int id = I();
      const SearchPointVector &v = pool.at(id)->GetClearance(as_->GetProjection());
      PI((long)v.size());
      for (const auto &i : v) {
        SP();
        OG(i.GetLocation());
        SP();
        PI(i.GetFlatLocation().x);
        SP();
        PI(i.GetFlatLocation().y);
      }
      SP();
      PI(Peek::Conv(*pool.at(id)));
    } else if (c == "clrclr") {
      int id = I();
      pool.at(id)->ClearClearance();
      std::printf("ok");
    } else if (c == "bbox") {
      int id = I();
      FlatBoundingBox b = pool.at(id)->GetBoundingBox(as_->GetProjection());
      PI(b.GetLowerLeft().x);
      SP();
      PI(b.GetLowerLeft().y);
      SP();
      PI(b.GetUpperRight().x);
      SP();
      PI(b.GetUpperRight().y);
    } else if (c == "setgl") {
      int id = I();
      pool.at(id)->SetGroundLevel(N());
      std::printf("ok");
    } else if (c == "setfl") {
      int id = I();
      pool.at(id)->SetFlightLevel(AtmosphericPressure::HectoPascal(N()));
      std::printf("ok");
    } else if (c == "setact") {
      int id = I();
      pool.at(id)->SetActivity(ACT(I()));
      std::printf("ok");
    } else if (c == "info") {
      int id = I();
      const AbstractAirspace &p = *pool.at(id);
      PI((int)p.GetShape());
      SP();
      PI((int)p.GetClass());
      SP();
      PI((int)p.GetType());
      SP();
      PI((int)p.GetTypeOrClass());
      SP();
      PI((int)p.GetClassOrType());
      SP();
      B(p.IsBaseTerrain());
      SP();
      B(p.NeedGroundLevel());
      SP();
      B(p.IsActive());
      SP();
      for (const AirspaceAltitude *al : {&p.GetBase(), &p.GetTop()}) {
        PI((int)al->reference);
        SP();
        D(al->altitude);
        SP();
        D(al->flight_level);
        SP();
        D(al->altitude_above_terrain);
        SP();
      }
      std::printf("%s ", p.GetName());
      PI(Peek::Conv(p));
      SP();
      PI((long)p.GetPoints().size());
      SP();
      OG(p.GetReferenceLocation());
      SP();
      OG(p.GetCenter());
      SP();
      GeoBounds gb = p.GetGeoBounds();
      D(gb.GetWest().Native());
      SP();
      D(gb.GetEast().Native());
      SP();
      D(gb.GetSouth().Native());
      SP();
      D(gb.GetNorth().Native());
      SP();
      B(p.GetRadioFrequency().IsDefined());
    } else if (c == "alt") {
      int id = I();
      AircraftState s = ST();
      double margin = N();
      const AbstractAirspace &p = *pool.at(id);
      const AltitudeState &as = s;
      D(p.GetBaseAltitude(as));
      SP();
      D(p.GetTopAltitude(as));
      SP();
      B(p.GetBase().IsAbove(as, margin));
      SP();
      B(p.GetBase().IsBelow(as, margin));
      SP();
      B(p.GetTop().IsAbove(as, margin));
      SP();
      B(p.GetTop().IsBelow(as, margin));
      SP();
      B(p.Inside(as));
    } else if (c == "prefix") {
      int id = I();
      std::string pre = S();
      B(pool.at(id)->MatchNamePrefix(pre.c_str()));
    } else if (c == "amisc") {
      std::string op = S();
      if (op == "rfset") {
        int id = I(); unsigned khz = (unsigned)I();
        pool.at(id)->SetRadioFrequency(RadioFrequency::FromKiloHertz(khz));
        RadioFrequency g = pool.at(id)->GetRadioFrequency();
        B(g.IsDefined()); if (g.IsDefined()) { SP(); PI(g.GetKiloHertz()); }
      } else if (op == "wcdef") {
        AirspaceWarningConfig cfg{}; cfg.SetDefaults();
        PI(cfg.warning_time.count()); SP(); B(cfg.repetitive_sound); SP(); PI(cfg.acknowledgement_time.count()); SP(); PI(cfg.altitude_warning_margin);
        for (unsigned k2 = 0; k2 < AIRSPACECLASSCOUNT; ++k2) { SP(); B(cfg.class_warnings[k2]); }
      } else if (op == "isinv") {
        AirspaceInterceptSolution sol = AirspaceInterceptSolution::Invalid();
        sol.distance = N(); sol.elapsed_time = FloatDuration{N()}; sol.altitude = N();
        B(sol.IsValid()); sol.SetInvalid(); SP(); B(sol.IsValid()); SP(); D(sol.distance); SP(); D(sol.elapsed_time.count());
      } else if (op == "clrall") {
        as_->Clear(); pool.clear(); idof.clear(); slave = std::make_unique<Airspaces>();
        std::printf("ok");
      } else if (op == "shigh") {
        AirspaceAltitude x = ALT(); AirspaceAltitude y = ALT();
        B(AirspaceAltitude::SortHighest(x, y)); SP(); B(AirspaceAltitude::SortHighest(y, x));
      } else if (op == "th") {
        TerrainHeight th((int16_t)I());
        B(th.IsInvalid()); SP(); B(th.IsWater()); SP(); PI(th.GetValue());
      }
    } else if (c == "actm") {
      AirspaceActivity x = ACT(I());
      AirspaceActivity y = ACT(I());
      B(x.Matches(y));
      SP();
      B(x.equals(y));
    } else if (c == "rf") {
      unsigned khz = (unsigned)I();
      int off = I();
      RadioFrequency f = RadioFrequency::FromKiloHertz(khz);
      B(f.IsDefined());
      if (f.IsDefined()) {
        SP();
        PI(f.GetKiloHertz());
        f.OffsetKiloHertz(off);
        SP();
        B(f.IsDefined());
        if (f.IsDefined()) {
          SP();
          PI(f.GetKiloHertz());
        }
      }
      RadioFrequency g = RadioFrequency::FromMegaKiloHertz((unsigned)I(), (unsigned)I());
      SP();
      B(g.IsDefined());
      if (g.IsDefined()) {
        SP();
        PI(g.GetKiloHertz());
      }
      RadioFrequency h = RadioFrequency::Convert(N());
      SP();
      B(h.IsDefined());
      if (h.IsDefined()) {
        SP();
        PI(h.GetKiloHertz());
      }
    } else if (c == "setfls") {
      as_->SetFlightLevels(AtmosphericPressure::HectoPascal(N()));
      std::printf("ok");
    } else if (c == "setacts") {
      as_->SetActivity(ACT(I()));
      std::printf("ok");
    } else if (c == "clrclrs") {
      as_->ClearClearances();
      std::printf("ok");
    } else if (c == "sync") {
      GeoPoint l = GP();
      double r = N();
      AirspacePredicate pr = PRED();
      Serial s0 = slave->GetSerial();
      bool ch = slave->SynchroniseInRange(*as_, l, r, pr);
      B(ch);
      SP();
      B(s0 != slave->GetSerial());
      SP();
      IDS(collect(slave->QueryAll()));
    } else if (c == "filter") {
      GeoPoint l = GP();
      int cls = I();
      std::string pre = S();
      double dir = N();
      double dist = N();
      AirspaceFilterData f;
      f.cls = (AirspaceClass)cls;
      f.name_prefix = pre == "-" ? nullptr : pre.c_str();
      f.direction = Angle::Native(dir);
      f.distance = dist;
      AirspaceSelectInfoVector v = FilterAirspaces(*as_, l, f);
      PI((long)v.size());
      for (const auto &i : v) {
        const GeoVector &gv = i.GetVector(l, as_->GetProjection());
        SP();
        PI(IDOF(i.GetAirspacePtr()));
        SP();
        D(gv.distance);
        SP();
        D(gv.bearing.Native());
      }
    } else if (c == "soonest") {
      AircraftState s = ST();
      AirspaceAircraftPerformance p = PERF();
      double mt = N();
      AirspacePredicate pr = PRED();
      ConstAirspacePtr r = FindSoonestAirspace(*as_, s, p, pr, FloatDuration{mt});
      PI(r ? IDOF(r) : -1);
    } else if (c == "predchk") {
      int id = I();
      AirspacePredicate pr = PRED();
      B(pr(*pool.at(id)));
    } else if (c == "isort") {
      int id = I();
      GeoPoint start = GP();
      int n = I();
      AirspaceIntersectSort sorter(start, *pool.at(id));
      for (int k = 0; k < n; ++k) {
        double tt = N();
        GeoPoint p = GP();
        sorter.add(tt, p);
      }
      B(sorter.empty());
      SP();
      auto top = sorter.top();
      B(top.has_value());
      if (top) {
        SP();
        OG(*top);
      }
      SP();
      OVEC(sorter.all());
    } else if (c == "pgen") {
      AirspaceAircraftPerformance p = PERF();
      double d = N();
      double dh = N();
      D(p.SolutionGeneral(d, dh).count());
    } else if (c == "pvert") {
      AirspaceAircraftPerformance p = PERF();
      double d = N(), alt = N(), base = N(), top = N();
      double ia = 0;
      double r = p.SolutionVertical(d, alt, base, top, ia).count();
      D(r);
      if (r >= 0) {
        SP();
        D(ia);
      }
    } else if (c == "phor") {
      AirspaceAircraftPerformance p = PERF();
      double dmin = N(), dmax = N(), alt = N(), h = N();
      double id = 0;
      double r = p.SolutionHorizontal(dmin, dmax, alt, h, id).count();
      D(r);
      if (r >= 0) {
        SP();
        D(id);
      }
    } else if (c == "warn") {
      AirspaceWarningConfig cfg = WCFG();
      GlidePolar pol = WPOLAR();
      double ptg = N(), ptf = N();
      AircraftState s0st = FS();
      int nops = I();
      TaskStats noTs{};
      AirspaceWarningManager m(cfg, *as_);
      m.SetPredictionTimeGlide(FloatDuration{ptg});
      m.SetPredictionTimeFilter(FloatDuration{ptf});
      m.Reset(s0st);
      for (int k = 0; k < nops; ++k) {
        std::string op = S();
        Serial sb = m.GetSerial();
        bool changed = false;
        std::printf("%s| %s ", k ? " " : "", op.c_str());
        if (op == "u") {
          AircraftState st = FS();
          bool circ = I() != 0;
          unsigned dt = (unsigned)std::stoul(S());
          int hasts = I();
          TaskStats ts{};
          if (hasts) {
            ts.task_valid = I() != 0;
            ts.current_leg.location_remaining = GP();
            ts.current_leg.solution_remaining = WGR();
            changed = m.Update(st, pol, ts, circ, std::chrono::duration<unsigned>(dt));
          } else {
            changed = m.Update(st, pol, noTs, circ, std::chrono::duration<unsigned>(dt));
          }
        } else if (op == "ack") {
          m.Acknowledge(pool.at(I()));
        } else if (op == "ackw") {
          int id = I();
          m.AcknowledgeWarning(pool.at(id), I() != 0);
        } else if (op == "acki") {
          int id = I();
          m.AcknowledgeInside(pool.at(id), I() != 0);
        } else if (op == "ackd") {
          int id = I();
          m.AcknowledgeDay(pool.at(id), I() != 0);
        } else if (op == "acka") {
          m.AcknowledgeAll();
        } else if (op == "clear") {
          m.clear();
        } else if (op == "cfg") {
          m.SetConfig(WCFG());
        } else if (op == "ptg") {
          m.SetPredictionTimeGlide(FloatDuration{N()});
        } else if (op == "ptf") {
          m.SetPredictionTimeFilter(FloatDuration{N()});
        } else if (op == "rst") {
          m.Reset(FS());
        } else if (op == "pol") {
          pol = WPOLAR();
        } else if (op == "gcfg") {
          PCFG(m.GetConfig()); SP();
        } else if (op == "gproj") {
          GeoPoint gl = GP();
          FlatGeoPoint fp = m.GetProjection().ProjectInteger(gl);
          PI(fp.x); SP(); PI(fp.y); SP();
        } else if (op == "gnew") {
          AirspacePtr ap = pool.at(I());
          AirspaceWarning *nw = m.GetNewWarningPtr(ap);
          B(nw != nullptr); SP();
        }
        WL(m, changed, sb);
      }
    } else if (c == "perf") {
      int kind = I();
      AirspaceAircraftPerformance p{AirspaceAircraftPerformance::Simple{}};
      if (kind == 0) {
        GlidePolar pol = WPOLAR();
        p = AirspaceAircraftPerformance(pol);
      } else if (kind == 1) {
        double cutoff = N();
        int n = I();
        AircraftStateFilter f(cutoff);
        for (int k = 0; k < n; ++k) {
          AircraftState st = FS();
          if (k == 0) f.Reset(st);
          else f.Update(st);
        }
        p = AirspaceAircraftPerformance(f);
      } else if (kind == 2) {
        GlidePolar pol = WPOLAR();
        GlideResult gr = WGR();
        p = AirspaceAircraftPerformance(pol, gr);
      }
      PERFOUT(p);
      int nq = I();
      for (int k = 0; k < nq; ++k) {
        double d = N(), dh = N(), alt = N(), base = N(), top = N(), dmin = N(), dmax = N(), h = N();
        SP();
        D(p.SolutionGeneral(d, dh).count());
        double ia = 0;
        double rv = p.SolutionVertical(d, alt, base, top, ia).count();
        SP();
        D(rv);
        SP();
        D(ia);
        double id = 0;
        double rh = p.SolutionHorizontal(dmin, dmax, alt, h, id).count();
        SP();
        D(rh);
        SP();
        D(id);
      }
    } else if (c == "setgls") {
      w52_terrain_mode = I();
      as_->SetGroundLevels(RasterTerrain{});
      bool first_gl = true;
      for (const auto &kv : pool) {
        const AbstractAirspace &a = *kv.second;
        if (!first_gl) SP();
        first_gl = false;
        D(a.GetBase().altitude);
        SP();
        D(a.GetTop().altitude);
        SP();
        B(a.GetBase().NeedGroundLevel());
        SP();
        B(a.GetTop().NeedGroundLevel());
      }
    } else if (c == "vemp") {
      int id = I();
      RecVisitor v;
      AircraftState vs = ST();
      AirspaceAircraftPerformance vp = PERF();
      AirspaceInterceptSolution sl = v.Intercept(*pool.at(id), vs, vp);
      B(sl.IsValid());
    } else if (c == "aclr") {
      as_->Clear();
      PI(as_->GetSize()); SP(); B(as_->IsEmpty());
    } else if (c == "mterr") {
      TerrainHeight h((int16_t)I());
      B(h.IsInvalid()); SP(); B(h.IsWater()); SP(); PI(h.GetValue());
    } else if (c == "mser") {
      int n = I(); Serial sr; Serial z;
      for (int k = 0; k < n; ++k) ++sr;
      B(sr == z); SP(); B(sr != z);
    } else if (c == "mact") {
      AirspaceActivity x = ACT(I()); AirspaceActivity d;
      B(d.equals(x)); SP(); B(d.Matches(x));
    } else if (c == "mrf") {
      RadioFrequency f = RadioFrequency::FromKiloHertz((unsigned)I());
      B(f.IsDefined()); if (f.IsDefined()) { SP(); PI((unsigned)f.GetKiloHertz()); }
      f.Clear(); SP(); B(f.IsDefined());
    } else if (c == "mwcfg") {
      AirspaceWarningConfig wc{}; wc.SetDefaults(); PCFG(wc);
    } else if (c == "msol") {
      AirspaceInterceptSolution sol; sol.location = GP(); sol.distance = N(); sol.altitude = N(); sol.elapsed_time = FloatDuration{N()};
      B(sol.IsValid()); SP(); D(sol.distance); SP(); D(sol.elapsed_time.count());
      sol.SetInvalid(); SP(); B(sol.IsValid()); SP(); D(sol.distance); SP(); D(sol.elapsed_time.count()); SP(); OG(sol.location);
    } else if (c == "msort") {
      AirspaceAltitude x = ALT(); AirspaceAltitude y = ALT();
      B(AirspaceAltitude::SortHighest(x, y)); SP(); B(AirspaceAltitude::SortHighest(y, x)); SP(); B(AirspaceAltitude::SortHighest(x, x));
    } else if (c == "mfd") {
      AirspaceFilterData fd;
      PI((int)fd.cls); SP(); B(fd.name_prefix == nullptr); SP(); D(fd.direction.Native()); SP(); D(fd.distance);
    } else if (c == "msel") {
      int id = I(); GeoPoint l = GP();
      AirspaceSelectInfo si(pool.at(id));
      const GeoVector &v1 = si.GetVector(l, as_->GetProjection());
      D(v1.distance); SP(); D(v1.bearing.Native());
      si.ResetVector();
      const GeoVector &v2 = si.GetVector(l, as_->GetProjection());
      SP(); D(v2.distance); SP(); D(v2.bearing.Native()); SP(); PI(idof.at(&si.GetAirspace()));
    } else if (c == "msrf") {
      int id = I(); unsigned khz = (unsigned)I();
      pool.at(id)->SetRadioFrequency(RadioFrequency::FromKiloHertz(khz));
      B(pool.at(id)->GetRadioFrequency().IsDefined());
      if (pool.at(id)->GetRadioFrequency().IsDefined()) { SP(); PI(pool.at(id)->GetRadioFrequency().GetKiloHertz()); }
    } else {
      std::printf("unbekannt");
    }
    std::printf("\n");
  }
  return 0;
}
