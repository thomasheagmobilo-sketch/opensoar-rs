// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
#include <cstdlib>
#include <new>
/* Heap genullt: TaskStats::reset() setzt distance_max_total nie. Vor dem ersten Voll-Update steht damit 0 darin
   (statt Zufall), danach bleibt der letzte Wert auch ueber Reset() stehen und wird ungefiltert verglichen. */
void *operator new(std::size_t n) { if (void *p = std::calloc(1, n ? n : 1)) return p; throw std::bad_alloc(); }
void operator delete(void *p) noexcept { std::free(p); }
void operator delete(void *p, std::size_t) noexcept { std::free(p); }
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
#define class struct
#include "Math/Filter.hpp"
#undef class
#define private public
#define protected public
#include "Engine/Route/Config.hpp"
#include "Engine/Task/Computer/DistanceStatComputer.hpp"
#include "Engine/Task/Computer/ElementStatComputer.hpp"
#include "Engine/Task/Computer/IncrementalSpeedComputer.hpp"
#include "Engine/Task/Computer/TaskStatsComputer.hpp"
#include "Engine/Task/Computer/TaskVarioComputer.hpp"
#include "Engine/Task/Computer/WindowStatsComputer.hpp"
#include "Engine/Task/Factory/AbstractTaskFactory.hpp"
#include "Engine/Task/Factory/Create.hpp"
#include "Engine/Task/Factory/TaskFactoryType.hpp"
#include "Engine/Task/Factory/TaskPointFactoryType.hpp"
#include "Engine/Task/ObservationZones/AnnularSectorZone.hpp"
#include "Engine/Task/Unordered/GotoTask.hpp"
#include "Engine/Task/ObservationZones/Boundary.hpp"
#include "Engine/Task/ObservationZones/CylinderZone.hpp"
#include "Engine/Task/ObservationZones/KeyholeZone.hpp"
#include "Engine/Task/ObservationZones/LineSectorZone.hpp"
#include "Engine/Task/ObservationZones/ObservationZoneClient.hpp"
#include "Engine/Task/ObservationZones/ObservationZonePoint.hpp"
#include "Engine/Task/ObservationZones/SectorZone.hpp"
#include "Engine/Task/ObservationZones/SymmetricSectorZone.hpp"
#include "Engine/Task/Ordered/FinishConstraints.hpp"
#include "Engine/Task/Ordered/OrderedTask.hpp"
#include "Engine/Task/Unordered/AbortIntersectionTest.hpp"
#include "Engine/Task/Ordered/Points/AATPoint.hpp"
#include "Engine/Task/Solvers/TaskBestMc.hpp"
#include "Engine/Task/Solvers/TaskCruiseEfficiency.hpp"
#include "Engine/Task/Solvers/TaskEffectiveMacCready.hpp"
#include "Engine/Task/Solvers/TaskGlideRequired.hpp"
#include "Engine/Task/Solvers/TaskMacCreadyRemaining.hpp"
#include "Engine/Task/Solvers/TaskMacCreadyTotal.hpp"
#include "Engine/Task/Solvers/TaskMacCreadyTravelled.hpp"
#define class struct
#include "Engine/Task/Solvers/TaskMinTarget.hpp"
#include "Engine/Task/Solvers/TaskOptTarget.hpp"
#include "Engine/Task/Ordered/AATIsolineSegment.hpp"
#undef class
#include "Engine/Task/PathSolvers/IsolineCrossingFinder.hpp"
#include "Engine/Task/Ordered/Points/AATPoint.hpp"
#include "Geo/GeoEllipse.hpp"
#include "util/DereferenceIterator.hxx"
#include "Engine/Task/Ordered/Points/ASTPoint.hpp"
#include "Engine/Task/Ordered/Points/FinishPoint.hpp"
#include "Engine/Task/Ordered/Points/OrderedTaskPoint.hpp"
#include "Engine/Task/Ordered/Points/StartPoint.hpp"
#include "Engine/Task/Ordered/Settings.hpp"
#include "Engine/Task/Ordered/SmartTaskAdvance.hpp"
#include "Engine/Task/PathSolvers/TaskDijkstraMax.hpp"
#include "Engine/Task/PathSolvers/TaskDijkstraMin.hpp"
#include "Engine/Task/Ordered/StartConstraints.hpp"
#include "Engine/Task/TaskManager.hpp"
#include "Engine/Task/Unordered/AlternateTask.hpp"
#include "Engine/Waypoint/Waypoints.hpp"
#include "Engine/Task/Points/SampledTaskPoint.hpp"
#include "Engine/Task/Points/ScoredTaskPoint.hpp"
#include "Engine/Task/Points/TaskLeg.hpp"
#include "Engine/Task/Points/TaskPoint.hpp"
#include "Engine/Task/Points/TaskWaypoint.hpp"
#include "Engine/Task/Shapes/FAITriangleArea.hpp"
#include "Engine/Task/Shapes/FAITrianglePointValidator.hpp"
#include "Engine/Task/Shapes/FAITriangleRules.hpp"
#include "Engine/Task/Shapes/FAITriangleSettings.hpp"
#include "Engine/Task/Shapes/FAITriangleTask.hpp"
#include "Engine/Task/Stats/CommonStats.hpp"
#include "Engine/Task/Stats/DistanceStat.hpp"
#include "Engine/Task/Stats/ElementStat.hpp"
#include "Engine/Task/Stats/StartStats.hpp"
#include "Engine/Task/Stats/TaskStats.hpp"
#include "Engine/Task/Stats/TaskSummary.hpp"
#include "Engine/Task/Stats/TaskVario.hpp"
#include "Engine/Task/Stats/WindowStats.hpp"
#include "Engine/Task/TaskBehaviour.hpp"
#include "Engine/Task/TaskEvents.hpp"
#include "Engine/Task/TaskInterface.hpp"
#include "Engine/Task/TaskType.hpp"
#include "Engine/Task/Visitors/TaskPointVisitor.hpp"
#include "Engine/Waypoint/Ptr.hpp"
#include "Engine/Waypoint/Waypoint.hpp"
#include "Geo/Flat/FlatProjection.hpp"
#include "Geo/GeoPoint.hpp"
#include "Geo/GeoVector.hpp"
#include "Geo/SearchPoint.hpp"
#include "Geo/SearchPointVector.hpp"
#include "Math/Angle.hpp"
#include "Math/Filter.hpp"
#include "NMEA/Validity.hpp"
#include "Navigation/Aircraft.hpp"
#include "time/FloatDuration.hxx"
#include "time/Stamp.hpp"


double FAITriangleSettings::GetThreshold() const
{
  switch (threshold) {
  case Threshold::FAI:
    return FAITriangleRules::LARGE_THRESHOLD_FAI;

  case Threshold::KM500:
    return FAITriangleRules::LARGE_THRESHOLD_500;

  case Threshold::MAX:
    return 0.0;
  }

  return 0.0;
}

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
static Angle AN() { return Angle::Native(N()); }
static Angle AN(double x) { return Angle::Native(x); }
static int I() { return std::stoi(t[ti++]); }
static unsigned UI() { return (unsigned)std::stoul(t[ti++]); }
static bool IB() { return I() != 0; }
static void B(bool v) { std::printf("%d", v ? 1 : 0); }
static void SP() { std::printf(" "); }
static void U(unsigned v) { std::printf("%u", v); }

static GeoPoint GP() { return GeoPoint(AN(), AN()); }
static void PR(const GeoPoint &p) {
  D(p.longitude.Native()); SP();
  D(p.latitude.Native());
}
/* rand() des Originals (CylinderZone.cpp:47): plattformabhaengig. Der Port legt
   eine feste Kongruenzfolge fest; der Treiber ueberschreibt rand() gleich. */
static uint64_t rand_state = 1;
extern "C" int rand(void) {
  rand_state = (rand_state * 1103515245ULL + 12345ULL) & 0x7fffffffULL;
  return (int)(rand_state >> 16);
}
/* Das Original schleift ohne Grenze (CylinderZone.cpp:45); darum vorab
   pruefen, ob dieselbe Suche (360 Grad x 90 Stufen) einen Treffer hat. */
static bool RP_ok(const ObservationZonePoint &z, double radius, double mag) {
  const double dmag = std::max(std::min(radius, 100.0), radius * mag);
  for (int dg = 0; dg < 360; ++dg)
    for (int k = 0; k < 90; ++k) {
      const GeoVector vec((0.1 + k / 100.0) * dmag, Angle::Degrees(dg));
      if (z.IsInSector(vec.EndPoint(z.GetReference()))) return true;
    }
  return false;
}
static void RP(const ObservationZonePoint &z, double radius) {
  const double mags[2] = {0.3, 1.0};
  for (double m : mags) {
    SP();
    if (RP_ok(z, radius, m)) PR(z.GetRandomPointInSector(m));
    else std::printf("x");
  }
}
static void V(const GeoVector &v) {
  D(v.distance); SP();
  D(v.bearing.Native());
}

static WaypointPtr make_wp(const GeoPoint &loc, unsigned id) {
  auto wp = std::make_shared<Waypoint>(loc);
  wp->elevation = 0;
  wp->has_elevation = false;
  wp->id = id;
  return wp;
}

static void print_boundary(const OZBoundary &boundary) {
  U((unsigned)std::distance(boundary.begin(), boundary.end()));
  for (const auto &p : boundary) {
    SP(); PR(p);
  }
}

static FlatProjection make_projection(const GeoPoint &center) {
  return FlatProjection(center);
}

struct SimpleTaskPoint final : public TaskPoint {
  SimpleTaskPoint(TaskPointType type, const GeoPoint &loc)
    : TaskPoint(type, loc) {}

  GeoVector GetVectorRemaining(const GeoPoint &ref) const noexcept override {
    return ref.DistanceBearing(GetLocation());
  }

  double GetElevation() const noexcept override { return 0; }
};

struct CountingEvents final : public TaskEvents {
  unsigned count = 0;
  void EnterTransition(const TaskWaypoint &) noexcept override { ++count; }
  void ExitTransition(const TaskWaypoint &) noexcept override { ++count; }
  void ActiveAdvanced(const TaskWaypoint &, int) noexcept override { ++count; }
  void RequestArm(const TaskWaypoint &) noexcept override { ++count; }
  void TaskStart() noexcept override { ++count; }
  void TaskFinish() noexcept override { ++count; }
};

struct TestTask final : public TaskInterface {
  unsigned active;

  explicit TestTask(TaskType type, unsigned _active)
    : TaskInterface(type), active(_active) {}

  unsigned TaskSize() const noexcept override { return 3; }
  void SetActiveTaskPoint(unsigned i) noexcept override { active = i; }
  TaskWaypoint *GetActiveTaskPoint() const noexcept override { return nullptr; }
  bool IsValidTaskPoint(int offset) const noexcept override {
    const int i = (int)active + offset;
    return i >= 0 && i < (int)TaskSize();
  }
  bool Update(const AircraftState &, const AircraftState &,
              const GlidePolar &) noexcept override { return false; }
  bool UpdateIdle(const AircraftState &, const GlidePolar &) noexcept override {
    return false;
  }
};

struct TestTaskWaypoint final : public TaskWaypoint {
  TestTaskWaypoint(TaskPointType type, WaypointPtr &&wp)
    : TaskWaypoint(type, std::move(wp)) {}

  GeoVector GetVectorRemaining(const GeoPoint &ref) const noexcept override {
    return ref.DistanceBearing(GetLocation());
  }

  double GetElevation() const noexcept override { return GetBaseElevation(); }
};

struct CountingVisitor final : public TaskPointConstVisitor {
  unsigned count = 0;
  void Visit(const TaskPoint &) override { ++count; }
};

struct TestSampledPoint final : public SampledTaskPoint {
  using SampledTaskPoint::AddInsideSample;
  using SampledTaskPoint::SampledTaskPoint;
};

struct TestScoredPoint final : public ScoredTaskPoint {
  explicit TestScoredPoint(const GeoPoint &loc, bool scored)
    : ScoredTaskPoint(loc, scored) {}

  bool CheckEnterTransition(const AircraftState &,
                            const AircraftState &) const noexcept override {
    return true;
  }

  bool CheckExitTransition(const AircraftState &,
                           const AircraftState &) const noexcept override {
    return true;
  }
};

struct TestOrderedPoint final : public OrderedTaskPoint {
  TestOrderedPoint(const GeoPoint &loc, double radius, WaypointPtr wp,
                   const TaskBehaviour &tb)
    : OrderedTaskPoint(TaskPointType::AST,
                       std::make_unique<CylinderZone>(loc, radius),
                       std::move(wp), false) {
    SetTaskBehaviour(tb);
  }

  double GetElevation() const noexcept override { return GetBaseElevation(); }
};

static bool w4_adv = false;   /* w4c_advance: Startbedingungen require_arm/score_exit, AST score_exit */
static bool w4_adv_ra = false, w4_adv_se = false, w4_adv_ast = false;
static std::unique_ptr<OrderedTaskPoint> make_leg_point(const GeoPoint &loc,
                                                        double radius,
                                                        unsigned id,
                                                        TaskPointType type,
                                                        const TaskBehaviour &tb,
                                                        const OrderedTaskSettings &settings,
                                                        unsigned kind = 0) {
  std::unique_ptr<OrderedTaskPoint> p;
  /* kind: Bit 0 = AAT-Punkt (nur Zwischenpunkte), Bit 1 = Sektor statt Zylinder */
  auto make_oz = [&]() -> std::unique_ptr<ObservationZonePoint> {
    if ((kind & 4) && (type == TaskPointType::START || type == TaskPointType::FINISH))
      return std::make_unique<LineSectorZone>(loc, radius);
    if (kind & 2)
      return std::make_unique<SymmetricSectorZone>(loc, radius);
    return std::make_unique<CylinderZone>(loc, radius);
  };
  switch (type) {
  case TaskPointType::START: {
    StartConstraints c = settings.start_constraints;
    p = std::make_unique<StartPoint>(make_oz(),
                                     make_wp(loc, id), tb, c);
    break;
  }
  case TaskPointType::FINISH: {
    FinishConstraints c = settings.finish_constraints;
    p = std::make_unique<FinishPoint>(make_oz(),
                                      make_wp(loc, id), tb, c);
    break;
  }
  default:
    if (kind & 1)
      p = std::make_unique<AATPoint>(make_oz(), make_wp(loc, id), tb);
    else
      {
        auto ast = std::make_unique<ASTPoint>(make_oz(),
                                              make_wp(loc, id), tb, w4_adv && w4_adv_ast);
        /* cova9: ASTPoint::SetScoreExit (ASTPoint.hpp:45) - der 4. Konstruktorparameter ist boundary_scored, nicht score_exit */
        if (w4_adv && w4_adv_ast) ast->SetScoreExit(true);
        p = std::move(ast);
      }
    break;
  }
  p->SetOrderedTaskSettings(settings);
  return p;
}

static void read_states(AircraftState &now, AircraftState &last) {
  now.time = TimeStamp{FloatDuration{N()}};
  last.time = TimeStamp{FloatDuration{N()}};
  now.location = GP();
  last.location = GP();
}

static GlideResult glide_result(bool ok, double alt_diff, double time) {
  GlideResult r;
  r.Reset();
  r.validity = ok ? GlideResult::Validity::OK
    : GlideResult::Validity::NO_SOLUTION;
  r.altitude_difference = alt_diff;
  r.time_elapsed = FloatDuration{time};
  return r;
}

#undef protected
#undef private


/* ---- W4B1: Aufgabenkette fuer die Loeser-Befehle ---- */
struct W4 {
  std::vector<std::unique_ptr<OrderedTaskPoint>> pts;
  std::vector<AircraftState> st;
  GlideSettings gset;
  GlidePolar gp{0};
  unsigned active = 0;
  FlatProjection proj;
};
/* Erweiterter Kettenmodus (W4C): je Punkt zusaetzlich kind mn mx */
static bool w4_ext = false;
static bool w4_cons = false;  /* nur x_-Befehle: Start-/Zielbedingungen lesen */
using W4List = DereferenceContainerAdapter<const std::vector<std::unique_ptr<OrderedTaskPoint>>,
                                           OrderedTaskPoint>;

/* wie drv_engine_glide: nicht definierte Felder (C++ uninitialisiert) auf 0 */
static void w4_canonical(GlideResult &r) {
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
    /* SolveVertical setzt time_virtual nicht (uninitialisiert) */
    r.time_virtual = {};
  }
}

static void GR(GlideResult r) {
  w4_canonical(r);
  B(r.IsOk()); SP(); U((unsigned)r.validity); SP();
  D(r.v_opt); SP(); V(r.vector); SP();
  D(r.time_elapsed.count()); SP(); D(r.time_virtual.count()); SP();
  D(r.height_climb); SP(); D(r.height_glide); SP();
  D(r.altitude_difference); SP(); D(r.start_altitude); SP();
  D(r.min_arrival_altitude); SP(); D(r.pure_glide_height); SP();
  D(r.head_wind);
}

/* mc bugs ballast drift n active {lon lat radius ent}*n nst {time lon lat alt gs track windb winds}*nst */
static void w4c_print_targets(const W4 &t) {
  for (const auto &p : t.pts)
    if (p->GetType() == TaskPointType::AAT) {
      PR(static_cast<const AATPoint &>(*p).GetTarget());
      SP();
    }
}

static void w4_read(W4 &t) {
  const double mc = N(), bugs = N(), ballast = N();
  const bool drift = IB();
  const unsigned n = UI();
  t.active = UI();
  t.gset.SetDefaults();
  t.gset.predict_wind_drift = drift;
  t.gp = GlidePolar(0, bugs, ballast);
  t.gp.SetMC(mc);
  TaskBehaviour tb;
  tb.SetDefaults();
  OrderedTaskSettings settings;
  settings.SetDefaults();
  if (w4_adv) {
    settings.start_constraints.require_arm = w4_adv_ra;
    settings.start_constraints.score_exit = w4_adv_se;
  }
  double fai_height = 0;
  if (w4_cons) {
    /* Start-/Zielbedingungen: max_speed max_height href fmin fref fai faih open_von open_bis (Minute des Tages, 9999 = ungueltig) */
    settings.start_constraints.max_speed = N();
    settings.start_constraints.max_height = UI();
    settings.start_constraints.max_height_ref = IB() ? AltitudeReference::MSL : AltitudeReference::AGL;
    settings.finish_constraints.min_height = UI();
    settings.finish_constraints.min_height_ref = IB() ? AltitudeReference::MSL : AltitudeReference::AGL;
    const bool fai = IB();
    settings.start_constraints.fai_finish = fai;
    settings.finish_constraints.fai_finish = fai;
    fai_height = N();
    const unsigned ov = UI(), ob = UI();
    if (ov != 9999)
      settings.start_constraints.open_time_span =
        RoughTimeSpan(RoughTime::FromMinuteOfDay(ov), RoughTime::FromMinuteOfDay(ob));
  }
  std::vector<GeoPoint> locs;
  std::vector<unsigned> ent;
  std::vector<unsigned> kinds(n, 0), mns(n, 0), mxs(n, 0);
  for (unsigned i = 0; i < n; ++i) {
    const GeoPoint pp = GP();
    const double r = N();
    const unsigned e = UI();
    if (w4_ext) {
      kinds[i] = UI();
      mns[i] = UI();
      mxs[i] = UI();
    }
    const TaskPointType type = i == 0 ? TaskPointType::START
      : (i + 1 == n ? TaskPointType::FINISH : TaskPointType::AST);
    t.pts.push_back(make_leg_point(pp, r, i + 1, type, tb, settings, kinds[i]));
    if (w4_cons && type == TaskPointType::FINISH)
      static_cast<FinishPoint &>(*t.pts[i]).SetFaiFinishHeight(fai_height);
    locs.push_back(pp);
    ent.push_back(e);
  }
  for (unsigned i = 0; i < n; ++i)
    t.pts[i]->SetNeighbours(i ? t.pts[i - 1].get() : nullptr,
                            i + 1 < n ? t.pts[i + 1].get() : nullptr);
  const auto projection = make_projection(locs[0]);
  for (unsigned i = 0; i < n; ++i) {
    t.pts[i]->UpdateOZ(projection);
    /* search_max_total ist in C++ uninitialisiert */
    t.pts[i]->SetSearchMaxTotal(SearchPoint(locs[i]));
    if (w4_ext && (kinds[i] & 1) && i > 0 && i + 1 < n) {
      /* AAT: Min/Max-Suchpunkte auf dem Rand (wie nach einer Pfadsuche) */
      const auto &bp = t.pts[i]->GetBoundaryPoints();
      t.pts[i]->SetSearchMin(bp[mns[i] % bp.size()]);
      t.pts[i]->SetSearchMax(bp[mxs[i] % bp.size()]);
    }
  }
  t.proj = projection;
  const unsigned nst = UI();
  for (unsigned i = 0; i < nst; ++i) {
    AircraftState s{};
    s.time = TimeStamp{FloatDuration{N()}};
    s.location = GP();
    s.altitude = N();
    s.ground_speed = N();
    s.true_airspeed = s.ground_speed;
    s.track = AN();
    const double wb = N(), wn = N();
    s.wind = SpeedVector(AN(wb), wn);
    t.st.push_back(s);
  }
  t.pts[0]->ScanActive(*t.pts[t.active < n ? t.active : n - 1]);
  for (unsigned i = 0; i < n; ++i) {
    if (ent[i] == 0) continue;
    AircraftState now{}, last{};
    now.time = TimeStamp{FloatDuration{10.0 + i}};
    last.time = TimeStamp{FloatDuration{9.0 + i}};
    now.location = locs[i];
    last.location = GeoPoint(Angle::Native(locs[i].longitude.Native() + 1.0),
                             locs[i].latitude);
    t.pts[i]->TransitionEnter(now, last);
    if (ent[i] == 2) {
      AircraftState now2{}, last2{};
      now2.time = TimeStamp{FloatDuration{20.0 + i}};
      last2.time = TimeStamp{FloatDuration{19.0 + i}};
      now2.location = last.location;
      last2.location = locs[i];
      t.pts[i]->TransitionExit(now2, last2, projection);
    }
  }
  {
    const double planned = t.pts[0]->ScanDistancePlanned();
    asm volatile("" : : "g"(planned) : "memory");
    const double trav = t.pts[0]->ScanDistanceTravelled(
        nst ? t.st[0].location : locs[0]);
    asm volatile("" : : "g"(trav) : "memory");
    const double rem = t.pts[0]->ScanDistanceRemaining(
        nst ? t.st[0].location : locs[0]);
    asm volatile("" : : "g"(rem) : "memory");
  }
  for (unsigned i = 0; i < n; ++i) {
    B(t.pts[i]->HasEntered()); SP();
    B(t.pts[i]->HasExited()); SP();
    D(t.pts[i]->GetElevation()); SP();
  }
}

static void make_task_points(OrderedTask &task, AbstractTaskFactory &factory,
                             const std::vector<WaypointPtr> &wps) {
  for (const auto &wp : wps) {
    auto tp = factory.CreateIntermediate(wp);
    if (!tp)
      continue;
    factory.Append(*tp);
  }
  task.UpdateGeometry();
}

static std::vector<WaypointPtr> make_waypoints(const std::vector<GeoPoint> &locs,
                                                const std::vector<unsigned> &ids,
                                                bool unique) {
  std::vector<WaypointPtr> result;
  for (unsigned i = 0; i < locs.size(); ++i) {
    if (!unique && i > 1 && i < 3 && !result.empty())
      result.push_back(result[1]);
    else
      result.push_back(make_wp(locs[i], ids[i]));
  }
  return result;
}


/* ---- W4B2: OrderedTask aufbauen und befliegen ---- */
struct OtOut {
  std::string s;
  void sep() { if (!s.empty()) s += ' '; }
  void d(double x) {
    uint64_t u; std::memcpy(&u, &x, 8);
    char b[24]; std::snprintf(b, sizeof b, "%016llx", (unsigned long long)u);
    sep(); s += b;
  }
  void u(unsigned x) { sep(); s += std::to_string(x); }
  void b(bool x) { sep(); s += x ? '1' : '0'; }
  void gp(const GeoPoint &p) { d(p.longitude.Native()); d(p.latitude.Native()); }
  void gv(const GeoVector &v) { d(v.distance); d(v.bearing.Native()); }
};
static void ot_gr(OtOut &o, GlideResult r) {
  w4_canonical(r);
  o.b(r.IsOk()); o.u((unsigned)r.validity); o.d(r.v_opt); o.gv(r.vector);
  o.d(r.time_elapsed.count()); o.d(r.time_virtual.count());
  o.d(r.height_climb); o.d(r.height_glide); o.d(r.altitude_difference);
  o.d(r.min_arrival_altitude); o.d(r.pure_glide_height); o.d(r.head_wind);
}
static void ot_ds(OtOut &o, const DistanceStat &x) {
  o.d(x.distance); o.d(x.speed); o.d(x.speed_incremental);
}
static void ot_es(OtOut &o, const ElementStat &e) {
  o.gp(e.location_remaining); o.gv(e.vector_remaining); o.gv(e.next_leg_vector);
  o.d(e.time_started.ToDuration().count()); o.d(e.time_elapsed.count());
  o.d(e.time_remaining_now.count()); o.d(e.time_remaining_start.count());
  o.d(e.time_planned.count()); o.d(e.gradient);
  ot_ds(o, e.remaining_effective); ot_ds(o, e.remaining); ot_ds(o, e.planned);
  ot_ds(o, e.travelled); ot_ds(o, e.pirker);
  ot_gr(o, e.solution_planned); ot_gr(o, e.solution_travelled);
  ot_gr(o, e.solution_remaining); ot_gr(o, e.solution_mc0);
}
static void ot_stats(OtOut &o, const TaskStats &s) {
  o.u(s.active_index);
  o.b(s.task_valid); o.b(s.has_targets); o.b(s.is_mat); o.b(s.has_optional_starts);
  o.b(s.task_finished); o.b(s.inside_oz); o.b(s.need_to_arm); o.b(s.flight_mode_final_glide);
  o.d(s.glide_required); o.d(s.cruise_efficiency); o.d(s.effective_mc); o.d(s.mc_best);
  o.d(s.distance_nominal); o.d(s.distance_max_total); o.d(s.distance_max);
  o.d(s.distance_min); o.d(s.distance_scored);
  o.d(s.inst_speed_slow); o.d(s.inst_speed_fast);
  ot_es(o, s.total); ot_es(o, s.current_leg);
  const bool started = s.start.HasStarted();   /* Reset() setzt nur time, Rest uninitialisiert */
  o.d(s.start.time.ToDuration().count());
  o.d(started ? s.start.altitude : 0.0); o.d(started ? s.start.ground_speed : 0.0);
}

struct OtTask {
  TaskBehaviour tb;
  OrderedTaskSettings settings;
  GlidePolar gp{0};
  std::unique_ptr<OrderedTask> task;
  std::vector<std::unique_ptr<OrderedTaskPoint>> pts;
  unsigned n = 0;
};

/* mc bugs ballast drift ftype aatmin maxspeed maxheight minfinish n {lon lat radius kind}*n */
static void ot_read(OtTask &r) {
  const double mc = N(), bugs = N(), ballast = N();
  const bool drift = IB();
  const unsigned ft = UI();
  r.gp = GlidePolar(0, bugs, ballast);
  r.gp.SetMC(mc);
  r.tb.SetDefaults();
  r.tb.glide.predict_wind_drift = drift;
  r.tb.task_type_default = static_cast<TaskFactoryType>(ft);
  r.settings.SetDefaults();
  r.settings.aat_min_time = std::chrono::duration<unsigned>(UI());
  r.settings.start_constraints.max_speed = N();
  r.settings.start_constraints.max_height = UI();
  r.settings.finish_constraints.min_height = UI();
  r.n = UI();
  r.task = std::make_unique<OrderedTask>(r.tb);
  r.task->SetOrderedTaskSettings(r.settings);
  for (unsigned i = 0; i < r.n; ++i) {
    const GeoPoint pp = GP();
    const double rad = N();
    const unsigned kind = UI();
    const TaskPointType type = i == 0 ? TaskPointType::START
      : (i + 1 == r.n ? TaskPointType::FINISH
         : ((kind & 1) ? TaskPointType::AAT : TaskPointType::AST));
    r.pts.push_back(make_leg_point(pp, rad, i + 1, type, r.tb, r.settings, kind));
    r.task->Append(*r.pts.back());
  }
  r.task->UpdateGeometry();
}

static AircraftState ot_state() {
  AircraftState s{}; s.g_load = 1; /* wie AircraftState::Reset() */
  s.time = TimeStamp{FloatDuration{N()}};
  s.location = GP();
  s.altitude = N();
  s.ground_speed = N();
  s.true_airspeed = s.ground_speed;
  s.track = AN();
  const double wb = N(), wn = N();
  s.wind = SpeedVector(AN(wb), wn);
  s.flying = IB();
  return s;
}

static void virt_all(const TaskPoint &t, const GeoPoint &ref) {
  SP(); U((unsigned)(uint8_t)t.GetType());
  SP(); PR(t.GetLocation());
  SP(); PR(t.GetLocationRemaining());
  SP(); V(t.GetVectorRemaining(ref));
  SP(); V(t.GetNextLegVector());
  SP(); D(t.GetElevation());
  SP(); B(t.HasTarget());
  SP(); D(t.Distance(ref));
  SP(); V(t.GetVectorRemaining(ref));
  SP(); D(t.GetElevation());
}

static void ot_summary(OtOut &o, OrderedTask &task) {
  o.u(task.TaskSize()); o.b(task.HasStart()); o.b(task.HasFinish());
  o.b(task.HasOptionalStarts()); o.u(task.GetActiveTaskPointIndex());
  {
    const auto errs = task.CheckTask();
    unsigned m = 0;
    for (unsigned k = 0; k < (unsigned)TaskValidationErrorType::COUNT; ++k)
      if (errs.Contains(static_cast<TaskValidationErrorType>(k))) m |= 1u << k;
    o.u(m);
  }
  o.b(task.IsFull()); o.b(task.HasTargets());
  o.b(task.GetStats().task_valid); o.b(task.GetStats().has_targets);
  o.b(task.GetStats().is_mat); o.b(task.GetStats().has_optional_starts);
  o.u(task.GetOptionalStartPointCount());
  for (unsigned i = 0; i < task.GetOptionalStartPointCount(); ++i)
    o.d(task.GetOptionalStartPoint(i).GetLocation().longitude.Native());
  { unsigned n = 0; for ([[maybe_unused]] const auto &x : task.GetOptionalStartPoints()) ++n; if (n) o.u(n); }
  o.u(task.GetLastIntermediateAchieved());
  {
    const auto ty = task.GetFactoryTypes(true);
    o.u(ty.size());
    for (auto x : ty) o.u((unsigned)x);
  }
  o.u((unsigned)task.GetTaskAdvance().GetState());
  if (task.TaskSize() > 0) o.u(task.GetPointSearchPoints(0).size());
}

/* ---- W4B3: Factory-Zustand und TaskManager-Treiberhilfen ---- */
static unsigned fac_mask_set(const TaskValidationErrorSet &e) {
  unsigned m = 0;
  for (unsigned k = 0; k < (unsigned)TaskValidationErrorType::COUNT; ++k)
    if (e.Contains(static_cast<TaskValidationErrorType>(k))) m |= 1u << k;
  return m;
}
static unsigned fac_mask_types(const LegalPointSet &s) {
  unsigned m = 0;
  for (unsigned k = 0; k < (unsigned)TaskPointFactoryType::COUNT; ++k)
    if (s.Contains(static_cast<TaskPointFactoryType>(k))) m |= 1u << k;
  return m;
}
static double fac_oz_size(const ObservationZonePoint &oz) {
  switch (oz.GetShape()) {
  case ObservationZone::Shape::SECTOR:
  case ObservationZone::Shape::SYMMETRIC_QUADRANT:
  case ObservationZone::Shape::CYLINDER:
  case ObservationZone::Shape::MAT_CYLINDER:
  case ObservationZone::Shape::ANNULAR_SECTOR:
    return static_cast<const CylinderZone &>(oz).GetRadius();
  case ObservationZone::Shape::LINE:
    return static_cast<const LineSectorZone &>(oz).GetLength();
  default:
    return -1;
  }
}
static void fac_state(OtOut &o, OrderedTask &task) {
  task.UpdateGeometry();   /* FAI_TRIANGLE-Validate liest sonst vector_planned uninitialisiert */
  task.UpdateGeometry();   /* zweiter Lauf: task_valid wird vor der Distanzaktualisierung berechnet (vector_planned frischer Beine uninitialisiert, UB) */
  AbstractTaskFactory &f = task.GetFactory();
  ot_summary(o, task);
  o.u(fac_mask_set(f.Validate()));
  o.u(fac_mask_set(f.ValidateFAIOZs()));
  o.u(fac_mask_set(f.ValidateMATOZs()));
  o.b(f.IsClosed()); o.b(f.IsUnique()); o.b(f.IsHomogeneous());
  o.u((unsigned)f.GetDefaultStartType());
  o.u((unsigned)f.GetDefaultIntermediateType());
  o.u((unsigned)f.GetDefaultFinishType());
  const unsigned n = task.TaskSize();
  for (unsigned i = 0; i < n; ++i) {
    const OrderedTaskPoint &tp = task.GetTaskPoint(i);
    o.u((unsigned)f.GetType(tp));
    o.u((unsigned)tp.GetObservationZone().GetShape());
    o.d(fac_oz_size(tp.GetObservationZone()));
    o.u(tp.GetWaypoint().id);
  }
  for (unsigned i = 0; i <= n; ++i) o.u(fac_mask_types(f.GetValidTypes(i)));
  /* cova7: Zusatzstartpunkte (Typ, Zonenform, Wegpunkt) */
  o.u((unsigned)task.GetOptionalStartPointCount());
  for (unsigned i = 0; i < task.GetOptionalStartPointCount(); ++i) {
    const OrderedTaskPoint &tp = task.GetOptionalStartPoint(i);
    o.u((unsigned)f.GetType(tp));
    o.u((unsigned)tp.GetObservationZone().GetShape());
    o.u(tp.GetWaypoint().id);
  }
}

struct ThrTest final : AbortIntersectionTest {
  double thr;
  explicit ThrTest(double t) : thr(t) {}
  bool Intersects(const AGeoPoint &d) const noexcept override { return d.longitude.Native() > thr; }
};

struct EvLog final : TaskEvents {
  std::vector<unsigned> v;
  void EnterTransition(const TaskWaypoint &tp) noexcept override { v.push_back(1); v.push_back(tp.GetWaypoint().id); }
  void ExitTransition(const TaskWaypoint &tp) noexcept override { v.push_back(2); v.push_back(tp.GetWaypoint().id); }
  void ActiveAdvanced(const TaskWaypoint &tp, int i) noexcept override { v.push_back(3); v.push_back(tp.GetWaypoint().id); v.push_back((unsigned)i); }
  void RequestArm(const TaskWaypoint &tp) noexcept override { v.push_back(4); v.push_back(tp.GetWaypoint().id); }
  void TaskStart() noexcept override { v.push_back(5); }
  void TaskFinish() noexcept override { v.push_back(6); }
};

static void tm_state(OtOut &o, TaskManager &tm, EvLog &ev) {
  o.u((unsigned)tm.GetMode());
  o.u(tm.GetActiveTaskPointIndex());
  o.b(tm.CheckTask()); o.b(tm.CheckOrderedTask()); o.b(tm.StatsValid());
  o.u((unsigned)tm.GetOrderedTask().TaskSize());
  { TaskStats ts = tm.GetStats();
    ot_stats(o, ts); }
  const CommonStats &c = tm.GetCommonStats();
  o.u((unsigned)c.task_type);
  o.b(c.active_has_next); o.b(c.active_has_previous); o.b(c.next_is_last); o.b(c.previous_is_first);
  o.b(c.landable_reachable);
  o.d(c.aat_time_remaining.count()); o.d(c.aat_speed_target); o.d(c.aat_speed_max); o.d(c.aat_speed_min);
  o.d(c.V_block); o.d(c.V_dolphin); o.d(c.current_risk_mc);
  o.b(c.TimeUnderStartMaxHeight.IsDefined()); o.d(c.TimeUnderStartMaxHeight.ToDuration().count());   /* mut2: task_manager.rs:255 */
    o.u((unsigned)tm.GetAlternates().size());
  for (const auto &ap : tm.GetAlternates()) { o.u(ap.waypoint->id); ot_gr(o, ap.solution); }
  { const AbortTask &ab = *tm.abort_task;
    o.u(ab.TaskSize()); o.u(ab.GetActiveIndex());
    for (unsigned i = 0; i < ab.TaskSize(); ++i) { o.u(ab.GetAlternate(i).GetWaypointPtr()->id); ot_gr(o, ab.task_points[i].solution); } }
  o.u((unsigned)ev.v.size());
  for (unsigned x : ev.v) o.u(x);
  ev.v.clear();
}

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream is(line);
    std::string c, a;
    t.clear();
    ti = 0;
    while (is >> a) t.push_back(a);
    if (t.empty()) continue;
    c = t[0];
    ti = 1;
    std::printf("%s ", c.c_str());
    w4_ext = false;
    w4_cons = false;
    if (c.rfind("x_", 0) == 0) {   /* x_<Befehl>: W4-Kette im erweiterten Format (kind mn mx je Punkt) */
      c = c.substr(2);
      w4_ext = true;
      w4_cons = true;
    }

    if (c == "tasktype") {
      U((unsigned)(uint8_t)TaskType(UI()));
    }

    else if (c == "taskfactorytype") {
      B(IsFai(static_cast<TaskFactoryType>(UI())));
    }

    else if (c == "route") {
      RoutePlannerConfig r;
      r.SetDefaults();
      r.mode = static_cast<RoutePlannerConfig::Mode>(UI());
      r.reach_calc_mode = static_cast<RoutePlannerConfig::ReachMode>(UI());
      r.reach_polar_mode = static_cast<RoutePlannerConfig::Polar>(UI());
      r.allow_climb = IB();
      r.use_ceiling = IB();
      r.safety_height_terrain = N();
      B(r.IsTerrainEnabled()); SP();
      B(r.IsAirspaceEnabled()); SP();
      B(r.IsReachEnabled()); SP();
      B(r.IsTurningReachEnabled()); SP();
      D(r.safety_height_terrain);
    }

    else if (c == "sectordefaults") {
      SectorDefaults d;
      d.SetDefaults();
      U((unsigned)d.start_type); SP();
      D(d.start_radius); SP();
      U((unsigned)d.turnpoint_type); SP();
      D(d.turnpoint_radius); SP();
      U((unsigned)d.finish_type); SP();
      D(d.finish_radius);
    }

    else if (c == "startmargins") {
      TaskStartMargins m;
      m.SetDefaults();
      m.max_speed_margin = N();
      m.max_height_margin = UI();
      D(m.max_speed_margin); SP();
      U(m.max_height_margin);
    }

    else if (c == "taskbehaviour") {
      TaskBehaviour tb;
      tb.SetDefaults();
      tb.auto_mc_mode = static_cast<TaskBehaviour::AutoMCMode>(UI());
      tb.auto_mc = IB();
      tb.optimise_targets_range = IB();
      tb.optimise_targets_bearing = IB();
      tb.optimise_targets_margin = std::chrono::duration<unsigned>{(unsigned)N()};
      tb.risk_gamma = N();
      tb.safety_mc = N();
      tb.safety_height_arrival = N();
      tb.task_type_default = static_cast<TaskFactoryType>(UI());
      tb.abort_task_mode = static_cast<AbortTaskMode>(UI());
      tb.route_planner.mode = static_cast<RoutePlannerConfig::Mode>(UI());
      D((double)tb.optimise_targets_margin.count()); SP();
      B(tb.auto_mc); SP();
      B(tb.optimise_targets_range); SP();
      B(tb.optimise_targets_bearing); SP();
      U((unsigned)tb.auto_mc_mode); SP();
      D(tb.risk_gamma); SP();
      D(tb.safety_mc); SP();
      D(tb.safety_height_arrival); SP();
      U((unsigned)tb.task_type_default); SP();
      U((unsigned)tb.abort_task_mode); SP();
      B(tb.IsAutoMCFinalGlideEnabled()); SP();
      B(tb.IsAutoMCCruiseEnabled()); SP();
      B(tb.route_planner.IsTerrainEnabled());
    }

    else if (c == "taskevents") {
      const GeoPoint loc = GP();
      auto wp = make_wp(loc, 1);
      TestTaskWaypoint tp(TaskPointType::AST, std::move(wp));
      CountingEvents events;
      events.EnterTransition(tp);
      events.ExitTransition(tp);
      events.ActiveAdvanced(tp, 1);
      events.RequestArm(tp);
      events.TaskStart();
      events.TaskFinish();
      U(events.count);
    }

    else if (c == "taskinterface") {
      TestTask task(static_cast<TaskType>(UI()), 1);
      U((unsigned)task.GetType()); SP();
      U(task.TaskSize()); SP();
      U(task.active); SP();
      B(false); SP();
      B(true); SP();
      B(false);
    }

    else if (c == "visitor") {
      const SimpleTaskPoint tp(TaskPointType::AST, GP());
      CountingVisitor visitor;
      visitor.Visit(tp);
      U(visitor.count);
    }

    else if (c == "waypoint") {
      const GeoPoint loc = GP();
      const double elev = N();
      const bool has_elev = IB();
      const unsigned id = UI();
      const auto wptype = static_cast<Waypoint::Type>(UI());
      const unsigned flags = UI();
      const bool close_flag = IB();
      Waypoint wp(loc);
      wp.elevation = elev;
      wp.has_elevation = has_elev;
      wp.id = id;
      wp.type = wptype;
      wp.flags.turn_point = (flags & 1) != 0;
      wp.flags.home = (flags & 2) != 0;
      wp.flags.start_point = (flags & 4) != 0;
      wp.flags.finish_point = (flags & 8) != 0;
      wp.flags.watched = (flags & 16) != 0;
      const GeoPoint test(Angle::Native(loc.longitude.Native() + 0.01),
                          loc.latitude);
      Waypoint other(loc);
      other.id = id;
      D(wp.location.latitude.Native()); SP();
      D(wp.location.longitude.Native()); SP();
      D(wp.GetElevationOrZero()); SP();
      U(wp.id); SP();
      B(wp.IsLandable()); SP();
      B(wp.IsAirport()); SP();
      B(wp.IsTurnpoint()); SP();
      B(wp.IsStartpoint()); SP();
      B(wp.IsFinishpoint()); SP();
      B(wp.IsCloseTo(test, close_flag ? 100000 : 1000)); SP();
      B(wp == other);
    }

    else if (c == "boundary") {
      const GeoPoint center = GP();
      const double radius = N();
      const Angle start = AN();
      const Angle end = AN();
      OZBoundary boundary;
      boundary.GenerateArcExcluding(center, radius, start, end);
      print_boundary(boundary);
    }

    else if (c == "ozpoint") {
      const GeoPoint ref = GP();
      const GeoPoint other = GP();
      const auto shape = static_cast<ObservationZone::Shape>(UI());
      CylinderZone a(shape, true, ref);
      CylinderZone b(shape, true, other);
      U((unsigned)a.GetShape()); SP();
      PR(a.GetReference()); SP();
      D(a.DistanceTo(other)); SP();
      B(a.Equals(b));
    }

    else if (c == "cylinder") {
      const GeoPoint center = GP();
      const double radius = N();
      const GeoPoint test = GP();
      CylinderZone oz(center, radius);
      U((unsigned)oz.GetShape()); SP();
      D(oz.GetRadius()); SP();
      B(oz.IsInSector(test)); SP();
      B(oz.CanStartThroughTop()); SP();
      B(oz.TransitionConstraint(test, center)); SP();
      D(oz.ScoreAdjustment()); SP();
      const auto boundary = oz.GetBoundary();
      print_boundary(boundary); SP();
      const auto clone = oz.Clone(test);
      PR(clone->GetReference()); SP();
      D(clone->DistanceTo(center)); SP();
      B(oz.Equals(*clone));
      RP(oz, static_cast<const CylinderZone &>(oz).GetRadius());
    }

    else if (c == "matcylinder") {
      const GeoPoint center = GP();
      const GeoPoint test = GP();
      auto oz = CylinderZone::CreateMatCylinderZone(center);
      U((unsigned)oz->GetShape()); SP();
      D(oz->GetRadius()); SP();
      B(oz->IsInSector(test)); SP();
      D(oz->ScoreAdjustment());
      RP(*oz, static_cast<const CylinderZone &>(*oz).GetRadius());
    }

    else if (c == "sector") {
      const GeoPoint center = GP();
      const double radius = N();
      const Angle start = AN();
      const Angle end = AN();
      const GeoPoint test = GP();
      SectorZone oz(center, radius, start, end);
      U((unsigned)oz.GetShape()); SP();
      D(oz.GetStartRadial().Native()); SP();
      D(oz.GetEndRadial().Native()); SP();
      PR(oz.GetSectorStart()); SP();
      PR(oz.GetSectorEnd()); SP();
      B(oz.IsInSector(test)); SP();
      D(oz.ScoreAdjustment()); SP();
      const auto boundary = oz.GetBoundary();
      print_boundary(boundary); SP();
      const auto clone = oz.Clone(test);
      B(oz.Equals(*clone));
      RP(oz, static_cast<const CylinderZone &>(oz).GetRadius());
    }

    else if (c == "annular") {
      const GeoPoint center = GP();
      const double outer = N();
      const Angle start = AN();
      const Angle end = AN();
      const double inner = N();
      const GeoPoint test = GP();
      AnnularSectorZone oz(center, outer, start, end, inner);
      U((unsigned)oz.GetShape()); SP();
      D(oz.GetInnerRadius()); SP();
      D(oz.GetRadius()); SP();
      B(oz.IsInSector(test)); SP();
      D(oz.ScoreAdjustment()); SP();
      const auto boundary = oz.GetBoundary();
      print_boundary(boundary); SP();
      const auto clone = oz.Clone(test);
      B(oz.Equals(*clone));
      /* w18: Winkel-Zugriffe */
      SP(); D(oz.GetStartRadial().Native()); SP(); D(oz.GetEndRadial().Native());
      oz.SetStartRadial(end); oz.SetEndRadial(start);
      SP(); D(oz.GetStartRadial().Native()); SP(); D(oz.GetEndRadial().Native()); SP(); B(oz.IsInSector(test));
      RP(oz, static_cast<const CylinderZone &>(oz).GetRadius());
    }

    else if (c == "symmetric") {
      const GeoPoint center = GP();
      const double radius = N();
      const Angle angle = AN();
      const unsigned legs = UI();
      const GeoPoint prev = GP();
      const GeoPoint next = GP();
      const GeoPoint test = GP();
      SymmetricSectorZone oz(center, radius);
      oz.SetSectorAngle(angle);
      const GeoPoint *p = nullptr;
      const GeoPoint *n = nullptr;
      if (legs == 1 || legs == 2) p = &prev;
      if (legs == 2 || legs == 3) n = &next;
      oz.SetLegs(p, n);
      U((unsigned)oz.GetShape()); SP();
      D(oz.GetStartRadial().Native()); SP();
      D(oz.GetEndRadial().Native()); SP();
      D(oz.GetSectorAngle().Native()); SP();
      PR(oz.GetSectorStart()); SP();
      PR(oz.GetSectorEnd()); SP();
      B(oz.IsInSector(test)); SP();
      const auto boundary = oz.GetBoundary();
      print_boundary(boundary); SP();
      const auto clone = oz.Clone(test);
      B(oz.Equals(*clone));
      RP(oz, static_cast<const CylinderZone &>(oz).GetRadius());
    }

    else if (c == "faisector") {
      const GeoPoint center = GP();
      const bool turnpoint = IB();
      const GeoPoint test = GP();
      auto oz = SymmetricSectorZone::CreateFAISectorZone(center, turnpoint);
      U((unsigned)oz->GetShape()); SP();
      D(oz->GetRadius()); SP();
      B(oz->IsInSector(test)); SP();
      const auto boundary = oz->GetBoundary();
      print_boundary(boundary);
      RP(*oz, static_cast<const CylinderZone &>(*oz).GetRadius());
    }

    else if (c == "bgastart") {
      const GeoPoint center = GP();
      const GeoPoint test = GP();
      auto oz = SymmetricSectorZone::CreateBGAStartSectorZone(center);
      U((unsigned)oz->GetShape()); SP();
      D(oz->GetRadius()); SP();
      B(oz->IsInSector(test)); SP();
      const auto boundary = oz->GetBoundary();
      print_boundary(boundary);
      RP(*oz, static_cast<const CylinderZone &>(*oz).GetRadius());
    }

    else if (c == "keyhole") {
      const GeoPoint center = GP();
      const double radius = N();
      const Angle angle = AN();
      const unsigned factory = UI();
      const GeoPoint test = GP();
      std::unique_ptr<ObservationZonePoint> oz;
      switch (factory) {
      case 0:
        oz = std::make_unique<KeyholeZone>(ObservationZone::Shape::CUSTOM_KEYHOLE,
                                           true, true, center, radius, angle);
        break;
      case 1:
        oz = KeyholeZone::CreateCustomKeyholeZone(center, radius, angle);
        break;
      case 2:
        oz = KeyholeZone::CreateDAeCKeyholeZone(center);
        break;
      case 3:
        oz = KeyholeZone::CreateBGAFixedCourseZone(center);
        break;
      default:
        oz = KeyholeZone::CreateBGAEnhancedOptionZone(center);
        break;
      }
      U((unsigned)oz->GetShape()); SP();
      D(static_cast<const KeyholeZone &>(*oz).GetInnerRadius()); SP();
      D(static_cast<const CylinderZone &>(*oz).GetRadius()); SP();
      B(oz->IsInSector(test)); SP();
      D(oz->ScoreAdjustment()); SP();
      const auto boundary = oz->GetBoundary();
      /* KeyholeZone's constructor never calls UpdateSector(), so the two
         last list entries (sector start/end, pushed first by GetBoundary())
         are uninitialised memory in the C++ original; print only the valid
         arc points (all but the last two). */
      {
        std::vector<GeoPoint> pts(boundary.begin(), boundary.end());
        const size_t n = pts.size() >= 2 ? pts.size() - 2 : 0;
        U((unsigned)n);
        for (size_t i = 0; i < n; ++i) {
          SP(); PR(pts[i]);
        }
      }
      /* w18: Winkel-Zugriffe */
      { const KeyholeZone &kz = static_cast<const KeyholeZone &>(*oz);
        SP(); D(kz.GetSectorAngle().Native()); SP(); D(kz.GetStartRadial().Native()); SP(); D(kz.GetEndRadial().Native()); }
    }

    else if (c == "line") {
      const GeoPoint center = GP();
      const double length = N();
      const GeoPoint test = GP();
      LineSectorZone oz(center, length);
      U((unsigned)oz.GetShape()); SP();
      D(oz.GetLength()); SP();
      B(oz.IsInSector(test)); SP();
      B(oz.TransitionConstraint(test, center)); SP();
      D(oz.ScoreAdjustment()); SP();
      const auto boundary = oz.GetBoundary();
      print_boundary(boundary);
      RP(oz, static_cast<const CylinderZone &>(oz).GetRadius());
    }

    else if (c == "ozmore") {
      /* k center radius a1 a2 inner newr test test2: alle Zonenarten, Setter, Standardkonstruktoren, Equals-Kombinationen */
      const unsigned k = UI();
      const GeoPoint center = GP();
      const double radius = N();
      const Angle a1 = AN();
      const Angle a2 = AN();
      const double inner = N();
      const double newr = N();
      const GeoPoint test = GP();
      const GeoPoint test2 = GP();
      std::unique_ptr<ObservationZonePoint> z[3];
      double rad[3][2] = {{0, 0}, {0, 0}, {0, 0}};
      if (k == 0) {
        auto x1 = std::make_unique<CylinderZone>(center, radius);
        auto x2 = std::make_unique<CylinderZone>(center, radius);
        x2->SetRadius(newr);
        auto x3 = std::make_unique<CylinderZone>(center);
        rad[0][0] = x1->GetRadius(); rad[1][0] = x2->GetRadius(); rad[2][0] = x3->GetRadius();
        z[0] = std::move(x1); z[1] = std::move(x2); z[2] = std::move(x3);
      } else if (k == 1) {
        auto x1 = std::make_unique<SectorZone>(center, radius, a1, a2);
        auto x2 = std::make_unique<SectorZone>(center, radius, a1, a2);
        x2->SetRadius(newr);
        auto x3 = std::make_unique<SectorZone>(center);
        rad[0][0] = x1->GetRadius(); rad[1][0] = x2->GetRadius(); rad[2][0] = x3->GetRadius();
        z[0] = std::move(x1); z[1] = std::move(x2); z[2] = std::move(x3);
      } else if (k == 2) {
        auto x1 = std::make_unique<AnnularSectorZone>(center, radius, a1, a2, inner);
        auto x2 = std::make_unique<AnnularSectorZone>(center, radius, a1, a2, inner);
        x2->SetRadius(newr);
        if (inner > 0) x2->SetInnerRadius(newr * 1.5); else x2->SetInnerRadius(newr * 0.5);
        auto x3 = std::make_unique<AnnularSectorZone>(center);
        rad[0][0] = x1->GetRadius(); rad[0][1] = x1->GetInnerRadius();
        rad[1][0] = x2->GetRadius(); rad[1][1] = x2->GetInnerRadius();
        rad[2][0] = x3->GetRadius(); rad[2][1] = x3->GetInnerRadius();
        z[0] = std::move(x1); z[1] = std::move(x2); z[2] = std::move(x3);
      } else if (k == 3) {
        auto x1 = std::make_unique<SymmetricSectorZone>(center, radius);
        x1->SetSectorAngle(a1);
        auto x2 = std::make_unique<SymmetricSectorZone>(center, radius);
        x2->SetSectorAngle(a1);
        x2->SetRadius(newr);
        auto x3 = std::make_unique<SymmetricSectorZone>(center);
        rad[0][0] = x1->GetRadius(); rad[1][0] = x2->GetRadius(); rad[2][0] = x3->GetRadius();
        rad[0][1] = x1->GetSectorAngle().Native(); rad[1][1] = x2->GetSectorAngle().Native(); rad[2][1] = x3->GetSectorAngle().Native();
        z[0] = std::move(x1); z[1] = std::move(x2); z[2] = std::move(x3);
      } else if (k == 4) {
        auto x1 = KeyholeZone::CreateCustomKeyholeZone(center, radius, a1);
        auto x2 = KeyholeZone::CreateCustomKeyholeZone(center, radius, a1);
        x2->SetInnerRadius(newr);
        auto x3 = KeyholeZone::CreateDAeCKeyholeZone(center);
        rad[0][0] = x1->GetRadius(); rad[0][1] = x1->GetInnerRadius();
        rad[1][0] = x2->GetRadius(); rad[1][1] = x2->GetInnerRadius();
        rad[2][0] = x3->GetRadius(); rad[2][1] = x3->GetInnerRadius();
        z[0] = std::move(x1); z[1] = std::move(x2); z[2] = std::move(x3);
      } else {
        auto x1 = std::make_unique<LineSectorZone>(center, radius);
        auto x2 = std::make_unique<LineSectorZone>(center, radius);
        x2->SetLength(newr);
        auto x3 = std::make_unique<LineSectorZone>(center);
        rad[0][0] = x1->GetLength(); rad[1][0] = x2->GetLength(); rad[2][0] = x3->GetLength();
        z[0] = std::move(x1); z[1] = std::move(x2); z[2] = std::move(x3);
      }
      for (int i = 0; i < 3; ++i) {
        U((unsigned)z[i]->GetShape()); SP();
        D(rad[i][0]); SP(); D(rad[i][1]); SP();
        B(z[i]->CanStartThroughTop()); SP();
        B(z[i]->TransitionConstraint(test, test2)); SP();
        B(z[i]->TransitionConstraint(test2, test)); SP();
        B(z[i]->IsInSector(test)); SP();
        PR(z[i]->GetReference()); SP();
        D(z[i]->DistanceTo(test2)); SP();
        const auto cl = z[i]->Clone(test2);
        B(z[i]->Equals(*cl)); SP();
        B(cl->Equals(*z[i])); SP();
        B(z[i]->Equals(*z[(i + 1) % 3])); SP();
        B(z[i]->Equals(*z[(i + 2) % 3]));
        if (k != 4) { SP(); print_boundary(z[i]->GetBoundary()); }
        RP(*z[i], rad[i][0] > 0 ? rad[i][0] : 1000.0); SP();
      }
      std::printf("0");
    }

    else if (c == "ozclient") {
      const GeoPoint center = GP();
      const double radius = N();
      const GeoPoint test = GP();
      const SimpleTaskPoint prev(TaskPointType::AST, GP());
      const SimpleTaskPoint next(TaskPointType::AST, GP());
      ObservationZoneClient client(std::make_unique<SectorZone>(center, radius));
      client.SetLegs(&prev, &next);
      U((unsigned)client.GetObservationZone().GetShape()); SP();
      D(static_cast<const CylinderZone &>(client.GetObservationZone()).GetRadius()); SP();
      B(client.IsInSector(test)); SP();
      B(client.CanStartThroughTop()); SP();
      B(client.TransitionConstraint(test, center)); SP();
      D(client.ScoreAdjustment()); SP();
      const auto boundary = client.GetBoundary();
      print_boundary(boundary); SP();
      const auto &sector = static_cast<const SectorZone &>(client.GetObservationZone());
      D(sector.GetStartRadial().Native()); SP();
      D(sector.GetEndRadial().Native());
    }

    else if (c == "faisettings") {
      FAITriangleSettings s;
      s.SetDefaults();
      const auto given = static_cast<FAITriangleSettings::Threshold>(UI());
      U((unsigned)s.threshold); SP();
      U((unsigned)given); SP();
      s.threshold = given;
      D(s.GetThreshold());
    }

    else if (c == "fairules") {
      const double d1 = N(), d2 = N(), d3 = N();
      const unsigned threshold = UI();
      const unsigned a = UI(), b = UI(), cc = UI();
      const GeoPoint p1 = GP(), p2 = GP(), p3 = GP();
      FAITriangleSettings s;
      s.threshold = static_cast<FAITriangleSettings::Threshold>(threshold);
      B(FAITriangleRules::CheckSmallTriangle(d1, d2, d3)); SP();
      B(FAITriangleRules::CheckLargeTriangle(d1, d2, d3)); SP();
      B(FAITriangleRules::CheckSmallTriangle(a, b, cc)); SP();
      B(FAITriangleRules::CheckLargeTriangle(a, b, cc)); SP();
      B(FAITriangleRules::TestDistances(d1, d2, d3, s)); SP();
      B(FAITriangleRules::TestDistances(p1, p2, p3, s));
    }

    else if (c == "faiarea") {
      const GeoPoint p1 = GP(), p2 = GP();
      const bool reverse = IB();
      const auto threshold = static_cast<FAITriangleSettings::Threshold>(UI());
      FAITriangleSettings s;
      s.threshold = threshold;
      std::array<GeoPoint, FAI_TRIANGLE_SECTOR_MAX> points;
      auto *end = GenerateFAITriangleArea(points.data(), p1, p2, reverse, s);
      U((unsigned)(end - points.data()));
      for (auto i = points.begin(); i != end; ++i) {
        SP(); PR(*i);
      }
    }

    else if (c == "faivalidator") {
      const bool unique = IB();
      const unsigned size = UI();
      const double d1 = N(), d2 = N(), d3 = N();
      const auto threshold = static_cast<FAITriangleSettings::Threshold>(UI());
      std::array<unsigned, 4> ids{UI(), UI(), UI(), UI()};
      TaskBehaviour tb;
      tb.SetDefaults();
      OrderedTask task(tb);
      task.SetFactory(TaskFactoryType::FAI_TRIANGLE);
      OrderedTaskSettings settings;
      settings.SetDefaults();
      settings.fai_triangle.threshold = threshold;
      task.SetOrderedTaskSettings(settings);
      auto &factory = task.GetFactory();
      const GeoPoint start = GeoPoint::Zero();
      std::vector<GeoPoint> locs{start};
      const std::array<double, 3> distances{d1, d2, d3};
      for (double d : distances) {
        const auto next = GeoVector(d, Angle::Zero()).EndPoint(locs.back());
        locs.push_back(next);
      }
      const auto wps = make_waypoints(locs, std::vector<unsigned>(ids.begin(), ids.end()), unique);
      for (unsigned i = 0; i < std::min(size, (unsigned)wps.size()); ++i) {
        std::unique_ptr<OrderedTaskPoint> tp;
        if (i == 0)
          tp = factory.CreateStart(wps[i]);
        else if (i + 1 == size)
          tp = factory.CreateFinish(wps[i]);
        else
          tp = factory.CreateIntermediate(wps[i]);
        if (tp)
          factory.Append(*tp);
      }
      task.UpdateGeometry();
      B(FAITriangleValidator::Validate(task));
    }

    else if (c == "faipointvalidator") {
      const bool unique = IB();
      const unsigned size = UI();
      const unsigned index = UI();
      N(); N(); N();
      const auto threshold = static_cast<FAITriangleSettings::Threshold>(UI());
      std::array<unsigned, 4> ids{UI(), UI(), UI(), UI()};
      std::array<GeoPoint, 4> locs{GP(), GP(), GP(), GP()};
      const GeoPoint candidate = GP();
      const unsigned cand_id = UI();
      const bool right = IB();
      TaskBehaviour tb;
      tb.SetDefaults();
      OrderedTask task(tb);
      task.SetFactory(TaskFactoryType::FAI_TRIANGLE);
      OrderedTaskSettings settings;
      settings.SetDefaults();
      settings.fai_triangle.threshold = threshold;
      task.SetOrderedTaskSettings(settings);
      auto &factory = task.GetFactory();
      const auto wps = make_waypoints(std::vector<GeoPoint>(locs.begin(), locs.end()),
                                      std::vector<unsigned>(ids.begin(), ids.end()),
                                      unique);
      for (unsigned i = 0; i < std::min(size, (unsigned)wps.size()); ++i) {
        std::unique_ptr<OrderedTaskPoint> tp;
        if (i == 0)
          tp = factory.CreateStart(wps[i]);
        else if (i + 1 == size)
          tp = factory.CreateFinish(wps[i]);
        else
          tp = factory.CreateIntermediate(wps[i]);
        if (tp)
          factory.Append(*tp);
      }
      task.UpdateGeometry();
      // cova7: index >= 100 steht fuer "keine Aufgabe" (nullptr), Index = index - 100
      FAITrianglePointValidator validator(index >= 100 ? nullptr : &task,
                                          index >= 100 ? index - 100 : index);
      const auto wp = make_wp(candidate, cand_id);
      B(validator.IsFAITrianglePoint(*wp, right));
    }

    else if (c == "diststat") {
      DistanceStat s;
      s.Reset();
      B(s.IsDefined()); SP();
      const double d = N();
      s.SetDistance(d);
      D(s.GetDistance()); SP();
      B(s.IsDefined());
    }

    else if (c == "diststatcomputer") {
      const double d = N(), time = N(), stamp = N();
      DistanceStat s;
      s.Reset();
      s.SetDistance(d);
      DistanceStatComputer c;
      c.CalcSpeed(s, FloatDuration{time});
      c.CalcIncrementalSpeed(s, TimeStamp{FloatDuration{stamp}});
      D(s.GetSpeed()); SP();
      D(s.GetSpeedIncremental());
    }

    else if (c == "incspeed") {
      IncrementalSpeedComputer c;
      DistanceStat s;
      s.Reset();
      c.Reset(s);  // last_time sonst uninitialisiert (TimeStamp()=default, Ctor setzt es nicht)
      for (unsigned i = 0; i < 3; ++i) {
        s.SetDistance(N());
        const auto stamp = TimeStamp{FloatDuration{N()}};
        c.Compute(s, stamp);
        D(s.GetSpeedIncremental());
        if (i != 2) SP();
      }
      c.Reset(s);
    }

    else if (c == "incspeed2") {
      const bool pos = IB();
      const unsigned n = UI();
      IncrementalSpeedComputer c(pos);
      DistanceStat s;
      s.Reset();
      c.Reset(s);
      for (unsigned i = 0; i < n; ++i) {
        const double dd = N();
        const double tt = N();
        if (dd < 0) s.Reset(); else s.SetDistance(dd);
        c.Compute(s, TimeStamp{FloatDuration{tt}});
        D(s.IsDefined() ? s.GetSpeedIncremental() : -1.0);  // Getter prueft IsDefined per assert
        if (i + 1 != n) SP();
      }
      c.Reset(s);
    }

    else if (c == "elementstat") {
      const GeoPoint loc = GP();
      const double ts = N(), alt_diff = N();
      const bool ok = IB();
      ElementStat e;
      e.Reset();
      e.location_remaining = loc;
      e.solution_remaining = glide_result(ok, alt_diff, alt_diff);
      e.SetTimes(FloatDuration{0}, TimeStamp{FloatDuration{ts}},
                 TimeStamp{FloatDuration{ts}});
      D(e.time_started.ToDuration().count()); SP();
      D(e.time_elapsed.count()); SP();
      D(e.time_remaining_now.count()); SP();
      D(e.time_remaining_start.count()); SP();
      D(e.time_planned.count()); SP();
      B(e.IsAchievable()); SP();
      B(e.remaining.IsDefined()); SP();
      B(e.planned.IsDefined());
    }

    else if (c == "elementstatcomputer") {
      const double d0 = N(), t0 = N(), d1 = N(), t1 = N();
      const double alt_diff = N();
      const bool ok = IB();
      ElementStat e;
      e.Reset();
      e.solution_remaining = glide_result(ok, alt_diff, alt_diff);
      e.travelled.SetDistance(d0);
      e.time_elapsed = FloatDuration{t0};
      ElementStatComputer c;
      c.Reset(e);
      c.CalcSpeeds(e, TimeStamp{FloatDuration{t0}});
      D(e.travelled.GetSpeed()); SP();
      e.travelled.SetDistance(d1);
      e.time_elapsed = FloatDuration{t1};
      c.CalcSpeeds(e, TimeStamp{FloatDuration{t1}});
      D(e.travelled.GetSpeed()); SP();
      D(e.travelled.GetSpeedIncremental());
    }

    else if (c == "startstats") {
      const double time = N(), alt = N(), speed = N();
      StartStats s;
      s.Reset();
      B(s.HasStarted()); SP();
      AircraftState ac{};
      ac.time = TimeStamp{FloatDuration{time}};
      ac.altitude = alt;
      ac.ground_speed = speed;
      s.SetStarted(ac);
      D(s.GetStartedTime().ToDuration().count()); SP();
      D(s.altitude); SP();
      D(s.ground_speed); SP();
      B(s.HasStarted());
    }

    else if (c == "taskstats") {
      const unsigned mode = UI();
      const bool automc = IB(), ok_mc0 = IB(), ok_rem = IB();
      const double diff_mc0 = N(), diff_rem = N(), elapsed = N();
      TaskStats s;
      s.reset();
      TaskBehaviour tb;
      tb.SetDefaults();
      tb.auto_mc = automc;
      tb.auto_mc_mode = static_cast<TaskBehaviour::AutoMCMode>(mode);
      s.total.solution_mc0 = glide_result(ok_mc0, diff_mc0, 0);
      s.total.solution_remaining = glide_result(ok_rem, diff_rem, 0);
      s.total.time_elapsed = FloatDuration{elapsed};
      const bool changed = s.calc_flight_mode(tb);
      B(changed); SP();
      B(s.flight_mode_final_glide); SP();
      D(s.GetEstimatedTotalTime().count());
    }

    else if (c == "tasksummary") {
      TaskSummary s;
      s.clear();
      for (unsigned i = 0; i < 36; ++i) {
        TaskSummaryPoint p{};
        p.d_planned = N();
        s.append(p);
      }
      const double d_remaining = N(), d_planned_update = N();
      s.update(d_remaining, d_planned_update);
      D(s.p_remaining); SP();
      U(s.active); SP();
      U((unsigned)s.pts.size());
      for (const auto &p : s.pts) {
        SP(); D(p.p);
      }
    }

    else if (c == "taskvario") {
      TaskVario v;
      v.Reset();
      D(v.get_value());
    }

    else if (c == "windowstats") {
      WindowStats s;
      s.Reset();
      B(s.IsDefined());
    }

    else if (c == "commonstats") {
      CommonStats s;
      s.Reset();
      s.ResetTask();
      B(s.landable_reachable); SP();
      D(s.aat_time_remaining.count()); SP();
      D(s.aat_speed_target); SP();
      D(s.aat_speed_max); SP();
      D(s.aat_speed_min); SP();
      U((unsigned)s.task_type); SP();
      B(s.active_has_next); SP();
      B(s.active_has_previous); SP();
      B(s.next_is_last); SP();
      B(s.previous_is_first); SP();
      D(s.V_block); SP();
      D(s.V_dolphin); SP();
      D(s.current_risk_mc); SP();
      D(s.height_min_working); SP();
      D(s.height_max_working); SP();
      D(s.height_fraction_working); SP();
      D(s.vario_scale_positive); SP();
      D(s.vario_scale_negative);
    }

    else if (c == "taskvariocomputer") {
      TaskVario v;
      v.Reset();
      TaskVarioComputer c;
      for (unsigned i = 0; i < 3; ++i) {
        auto r = glide_result(true, N(), 0);
        c.update(v, r);
        D(v.get_value());
        if (i != 2) SP();
        if (i == 2)
          c.reset(v, r);
      }
    }

    else if (c == "windowstatscomputer") {
      double times[5], distances[5];
      for (unsigned i = 0; i < 5; ++i) {
        times[i] = N();
        distances[i] = N();
      }
      const bool valid = IB(), started = IB(), finished = IB();
      WindowStatsComputer c;
      c.Reset();
      TaskStats ts{}; /* zero-init: WindowStats::Reset() leaves distance/speed uninitialised */
      ts.reset();
      ts.task_valid = valid;
      ts.task_finished = finished;
      if (started) {
        AircraftState ac{};
        ac.time = TimeStamp{FloatDuration{times[0]}};
        ts.start.SetStarted(ac);
      }
      WindowStats stats{}; /* zero-init: Reset() leaves distance/speed uninitialised */
      stats.Reset();
      for (unsigned i = 0; i < 5; ++i) {
        ts.total.travelled.SetDistance(distances[i]);
        c.Compute(TimeStamp{FloatDuration{times[i]}}, ts, stats);
      }
      B(stats.IsDefined()); SP();
      D(stats.duration.count()); SP();
      D(stats.distance); SP();
      D(stats.speed);
    }

    else if (c == "taskstatscomputer") {
      double times[5], distances[5];
      for (unsigned i = 0; i < 5; ++i) {
        times[i] = N();
        distances[i] = N();
      }
      const bool valid = IB(), started = IB(), finished = IB();
      TaskStats ts{}; /* zero-init: WindowStats::Reset() leaves distance/speed uninitialised */
      ts.reset();
      ts.task_valid = valid;
      ts.task_finished = finished;
      if (started) {
        AircraftState ac{};
        ac.time = TimeStamp{FloatDuration{times[0]}};
        ts.start.SetStarted(ac);
      }
      TaskStatsComputer c;
      c.Reset(ts);
      for (unsigned i = 0; i < 5; ++i) {
        ts.total.travelled.SetDistance(distances[i]);
        c.ComputeWindow(TimeStamp{FloatDuration{times[i]}}, ts);
      }
      D(c.inst_speed_slow.y[1]); SP();
      D(c.inst_speed_fast.y[1]); SP();
      B(ts.last_hour.IsDefined()); SP();
      D(ts.last_hour.duration.count()); SP();
      D(ts.last_hour.distance); SP();
      D(ts.last_hour.speed);
    }

    else if (c == "taskpoint") {
      const auto type = static_cast<TaskPointType>(UI());
      const GeoPoint loc = GP();
      const GeoPoint ref = GP();
      SimpleTaskPoint tp(type, loc);
      const auto vec = tp.GetVectorRemaining(ref);
      const auto next = tp.GetNextLegVector();
      U((unsigned)(uint8_t)type); SP();
      B(tp.IsIntermediatePoint()); SP();
      B(tp.HasTarget()); SP();
      D(tp.GetLocation().latitude.Native()); SP();
      D(tp.GetLocation().longitude.Native()); SP();
      D(tp.GetLocationRemaining().latitude.Native()); SP();
      D(tp.GetLocationRemaining().longitude.Native()); SP();
      V(vec); SP();
      V(next); SP();
      D(tp.Distance(ref));
      virt_all(tp, ref);
    }

    else if (c == "taskwaypoint") {
      const auto type = static_cast<TaskPointType>(UI());
      const GeoPoint loc = GP();
      const double elev = N();
      const bool has_elev = IB();
      const unsigned id = UI();
      auto wp = std::make_shared<Waypoint>(loc);
      wp->elevation = elev;
      wp->has_elevation = has_elev;
      wp->id = id;
      TestTaskWaypoint tp(type, std::move(wp));
      U((unsigned)tp.GetType()); SP();
      D(tp.GetWaypoint().location.latitude.Native()); SP();
      D(tp.GetWaypoint().location.longitude.Native()); SP();
      D(tp.GetElevation()); SP();
      U(tp.GetWaypoint().id); SP();
      B(tp.IsIntermediatePoint()); SP();
      B(tp.HasTarget());
      virt_all(tp, loc);
    }

    else if (c == "sampled") {
      const GeoPoint loc = GP();
      const bool scored = IB();
      const double radius = N();
      const GeoPoint center = GP();
      const GeoPoint sample = GP();
      TestSampledPoint sp(loc, scored);
      B(sp.IsBoundaryScored()); SP();
      B(sp.HasSampled()); SP();
      const CylinderZone oz(center, radius);
      const auto projection = make_projection(center);
      sp.UpdateOZ(projection, oz.GetBoundary());
      AircraftState state{};
      state.location = sample;
      sp.AddInsideSample(state, projection);
      /* search_max_total is uninitialised in the C++ constructor; the
         driver must set it before reading it (otherwise UB) */
      sp.SetSearchMaxTotal(SearchPoint(sample));
      PR(sp.GetLocation()); SP();
      PR(sp.GetLocationMin()); SP();
      PR(sp.GetLocationMax()); SP();
      PR(sp.GetLocationMaxTotal()); SP();
      U((unsigned)sp.GetBoundaryPoints().size()); SP();
      U((unsigned)sp.GetNominalPoints().size()); SP();
      U((unsigned)sp.GetSampledPoints().size()); SP();
      U((unsigned)sp.GetSearchPoints().size());
    }

    else if (c == "scored") {
      const GeoPoint loc = GP();
      const bool scored = IB();
      const double now_t = N(), last_t = N();
      const GeoPoint now = GP(), last = GP();
      TestScoredPoint tp(loc, scored);
      const auto projection = make_projection(loc);
      tp.UpdateOZ(projection, CylinderZone(loc, 1000).GetBoundary());
      AircraftState now_state{}, last_state{};
      now_state.time = TimeStamp{FloatDuration{now_t}};
      now_state.location = now;
      last_state.time = TimeStamp{FloatDuration{last_t}};
      last_state.location = last;
      tp.TransitionEnter(now_state, last_state);
      tp.TransitionExit(now_state, last_state, projection);
      B(tp.HasEntered()); SP();
      B(tp.HasExited()); SP();
      PR(tp.GetScoredState().location); SP();
      PR(tp.GetLocationTravelled()); SP();
      PR(tp.GetLocationRemaining()); SP();
      PR(tp.GetEnteredState().location); SP();
      PR(tp.GetExitedState().location); SP();
      D(tp.GetEnteredState().time.ToDuration().count()); SP();
      D(tp.GetExitedState().time.ToDuration().count());
    }

    else if (c == "taskleg") {
      const GeoPoint p0 = GP(), p1 = GP(), p2 = GP();
      const double radius = N();
      const unsigned s0 = UI(), s1 = UI(), s2 = UI();
      const GeoPoint ref = GP();
      TaskBehaviour tb;
      tb.SetDefaults();
      OrderedTaskSettings settings;
      settings.SetDefaults();
      auto a = make_leg_point(p0, radius, 1, TaskPointType::START, tb, settings);
      auto b = make_leg_point(p1, radius, 2, TaskPointType::AST, tb, settings);
      auto cc = make_leg_point(p2, radius, 3, TaskPointType::FINISH, tb, settings);
      a->SetNeighbours(nullptr, b.get());
      b->SetNeighbours(a.get(), cc.get());
      cc->SetNeighbours(b.get(), nullptr);
      const auto projection = make_projection(p0);
      a->UpdateOZ(projection);
      b->UpdateOZ(projection);
      cc->UpdateOZ(projection);
      const OrderedTaskPoint *active = a.get();
      if (s1 == 1) active = b.get();
      else if (s2 == 1) active = cc.get();
      /* search_max_total is uninitialised in C++; set it explicitly */
      a->SetSearchMaxTotal(SearchPoint(p0));
      b->SetSearchMaxTotal(SearchPoint(p1));
      cc->SetSearchMaxTotal(SearchPoint(p2));
      a->ScanActive(*active);
      (void)s0;
      D(a->ScanDistanceNominal()); SP();
      D(a->ScanDistancePlanned()); SP();
      D(a->ScanDistanceMaxTotal()); SP();
      D(a->ScanDistanceMax()); SP();
      D(a->ScanDistanceMin()); SP();
      D(a->ScanDistanceRemaining(ref)); SP();
      D(a->ScanDistanceScored(ref)); SP();
      D(a->ScanDistanceTravelled(ref)); SP();
      V(a->GetNominalLegVector()); SP();
      V(a->GetVectorPlanned()); SP();
      V(a->GetVectorTravelled()); SP();
      V(a->GetVectorRemaining(ref));
      virt_all(*a, ref);
    }

    else if (c == "orderedpoint") {
      const GeoPoint loc = GP();
      const double radius = N();
      const GeoPoint prev = GP();
      const GeoPoint next = GP();
      const unsigned state = UI();
      const bool entered = IB();
      TaskBehaviour tb;
      tb.SetDefaults();
      OrderedTaskSettings settings;
      settings.SetDefaults();
      auto a = make_leg_point(prev, radius, 1, TaskPointType::START, tb, settings);
      auto b = make_leg_point(loc, radius, 2, TaskPointType::AST, tb, settings);
      auto cc = make_leg_point(next, radius, 3, TaskPointType::FINISH, tb, settings);
      a->SetNeighbours(nullptr, b.get());
      b->SetNeighbours(a.get(), cc.get());
      cc->SetNeighbours(b.get(), nullptr);
      const auto projection = make_projection(loc);
      a->UpdateOZ(projection);
      b->UpdateOZ(projection);
      cc->UpdateOZ(projection);
      const OrderedTaskPoint *active = b.get();
      if (state == 0) active = cc.get();
      else if (state == 2) active = a.get();
      a->ScanActive(*active);
      if (entered) {
        AircraftState now_state{}, last_state{};
        now_state.time = TimeStamp{FloatDuration{1}};
        now_state.location = loc;
        last_state.location = GeoPoint(Angle::Native(loc.longitude.Native() + 1.0),
                                       loc.latitude);
        b->TransitionEnter(now_state, last_state);
      }
      /* ScanDistancePlanned() is declared [[gnu::pure]] although it stores
         vector_planned; a discarded result lets the compiler drop the call.
         Keep the result alive so the side effect really happens. */
      {
        const double planned = b->ScanDistancePlanned();
        asm volatile("" : : "g"(planned) : "memory");
      }
      b->ScanDistanceTravelled(loc);
      U((unsigned)b->GetActiveState()); SP();
      B(b->IsPast()); SP();
      B(b->IsCurrent()); SP();
      B(b->IsFuture()); SP();
      D(b->GetLocation().latitude.Native()); SP();
      D(b->GetLocation().longitude.Native()); SP();
      D(b->GetElevation()); SP();
      D(b->ScoreAdjustment()); SP();
      V(b->GetVectorPlanned()); SP();
      V(b->GetVectorTravelled()); SP();
      AircraftState ac{};
      ac.location = loc;
      B(b->IsInSector(ac)); SP();
      B(b->HasEntered());
    }

    else if (c == "startconstraints") {
      const double max_speed = N();
      const unsigned max_height = UI();
      const auto ref = static_cast<AltitudeReference>(UI());
      const bool fai = IB();
      const double speed = N(), alt = N(), elev = N(), margin_speed = N();
      const unsigned margin_height = UI();
      StartConstraints c;
      c.SetDefaults();
      c.max_speed = max_speed;
      c.max_height = max_height;
      c.max_height_ref = ref;
      c.fai_finish = fai;
      TaskStartMargins m;
      m.SetDefaults();
      m.max_speed_margin = margin_speed;
      m.max_height_margin = margin_height;
      AircraftState ac{};
      ac.altitude = alt;
      B(c.CheckSpeed(speed)); SP();
      B(c.CheckSpeed(speed, &m)); SP();
      B(c.CheckHeight(ac, elev)); SP();
      B(c.CheckHeight(ac, elev, &m));
    }

    else if (c == "finishconstraints") {
      const unsigned min_height = UI();
      const auto ref = static_cast<AltitudeReference>(UI());
      const double alt = N(), elev = N();
      FinishConstraints c;
      c.SetDefaults();
      c.min_height = min_height;
      c.min_height_ref = ref;
      AircraftState ac{};
      ac.altitude = alt;
      B(c.CheckHeight(ac, elev));
    }

    else if (c == "orderedsettings") {
      OrderedTaskSettings s;
      s.SetDefaults();
      D((double)s.aat_min_time.count()); SP();
      D(s.start_constraints.max_speed); SP();
      U(s.start_constraints.max_height); SP();
      U((unsigned)s.start_constraints.max_height_ref); SP();
      B(s.start_constraints.require_arm); SP();
      B(s.start_constraints.score_exit); SP();
      B(s.start_constraints.fai_finish); SP();
      U(s.finish_constraints.min_height); SP();
      U((unsigned)s.finish_constraints.min_height_ref); SP();
      B(s.finish_constraints.fai_finish); SP();
      U((unsigned)s.fai_triangle.threshold);
    }

    // W4B1-BEFEHLE
    else if (c == "tmcrem") {
      const bool incl = IB();
      const double S = N();
      W4 t; w4_read(t);
      W4List tl(t.pts);
      TaskMacCreadyRemaining tm(tl.begin(), tl.end(), t.active, t.gset, t.gp, incl);
      for (const auto &s : t.st) {
        GR(tm.glide_solution(s)); SP();
        GR(tm.get_active_solution()); SP();
        GR(tm.glide_sink(s, S)); SP();
      }
    }

    /* ---- W4C: AAT-Ziele, Isolinien, Zielloeser (erweiterter Kettenmodus) ---- */
    else if (c == "w4c_tmcrem") {
      const bool incl = IB();
      const unsigned np = UI();
      std::vector<std::pair<double, bool>> prs;
      for (unsigned i = 0; i < np; ++i) {
        const double pv = N();
        const bool f = IB();
        prs.emplace_back(pv, f);
      }
      w4_ext = true;
      W4 t; w4_read(t);
      w4_ext = false;
      W4List tl(t.pts);
      TaskMacCreadyRemaining tm(tl.begin(), tl.end(), t.active, t.gset, t.gp, incl);
      B(tm.has_targets()); SP();
      tm.target_save();
      for (const auto &pr : prs) {
        tm.set_range(pr.first, pr.second);
        t.pts[0]->ScanDistanceRemaining(t.pts[0]->GetLocation());
        B(tm.has_targets()); SP();
        w4c_print_targets(t);
        if (!t.st.empty()) { GR(tm.glide_solution(t.st[0])); SP(); }
      }
      tm.target_restore();
      w4c_print_targets(t);
      t.pts[0]->ScanDistanceRemaining(t.pts[0]->GetLocation());
      if (!t.st.empty()) { GR(tm.glide_solution(t.st[0])); SP(); }
    }

    else if (c == "w4c_mintarget") {
      const double trem = N(), p0 = N();
      w4_ext = true;
      W4 t; w4_read(t);
      w4_ext = false;
      W4List tl(t.pts);
      if (t.st.empty() || t.pts.size() < 3) {
        std::printf("skip ");
      } else {
        TaskMinTarget mt(tl, t.active, t.st[0], t.gset, t.gp, FloatDuration{trem},
                         static_cast<StartPoint &>(*t.pts[0]));
        const bool ht = mt.tm.has_targets();
        B(ht); SP();
        D(mt.search(p0)); SP();
        w4c_print_targets(t);
        if (ht) { GR(mt.res); SP(); }
      }
    }

    else if (c == "w4c_opttarget" || c == "w4c_opttarget_lock") {
      const double p0 = N();
      const unsigned ci = UI();
      w4_ext = true;
      W4 t; w4_read(t);
      w4_ext = false;
      W4List tl(t.pts);
      if (t.st.empty() || t.pts.size() < 3 || ci == 0 || ci + 1 >= t.pts.size() ||
          t.pts[ci]->GetType() != TaskPointType::AAT) {
        std::printf("skip ");
      } else {
        AATPoint &ap = static_cast<AATPoint &>(*t.pts[ci]);
        if (c == "w4c_opttarget_lock") ap.LockTarget(true);
        TaskOptTarget ot(tl, t.active, t.st[0], t.gset, t.gp, ap, t.proj,
                         static_cast<StartPoint &>(*t.pts[0]));
        const bool iv = ot.iso.IsValid();
        B(iv); SP();
        D(ot.search(p0)); SP();
        w4c_print_targets(t);
        if (iv && c != "w4c_opttarget_lock") { GR(ot.res); SP(); } /* gesperrt: res bleibt unitialisiert (TaskOptTarget.hpp res ohne Initialisierer) */
      }
    }

    else if (c == "w4c_aat") {
      const unsigned ci = UI();
      const unsigned nops = UI();
      struct Op { unsigned code; double a, b; GeoPoint loc; unsigned i; bool f; };
      std::vector<Op> ops;
      for (unsigned k = 0; k < nops; ++k) {
        Op o{UI(), 0, 0, GeoPoint::Invalid(), 0, false};
        switch (o.code) {
        case 0: o.loc = GP(); o.f = IB(); break;
        case 1: o.f = IB(); break;
        case 2: o.a = N(); o.f = IB(); break;
        case 3: o.a = N(); break;
        case 4: o.a = N(); o.b = N(); break;
        case 5: o.i = UI(); o.a = N(); break;
        case 6: case 7: case 8: o.i = UI(); break;
        }
        ops.push_back(o);
      }
      w4_ext = true;
      W4 t; w4_read(t);
      w4_ext = false;
      if (t.st.empty() || t.pts.size() < 3 || ci == 0 || ci + 1 >= t.pts.size() ||
          t.pts[ci]->GetType() != TaskPointType::AAT) {
        std::printf("skip ");
      } else {
        AATPoint &ap = static_cast<AATPoint &>(*t.pts[ci]);
        for (const auto &o : ops) {
          const AircraftState &s = t.st[o.i % t.st.size()];
          switch (o.code) {
          case 0: ap.SetTarget(o.loc, o.f); break;
          case 1: ap.LockTarget(o.f); break;
          case 2: B(ap.SetRange(o.a, o.f)); SP(); break;
          case 3: { const auto rr = ap.GetTargetRangeRadial(o.a);
                    D(rr.range); SP(); D(rr.radial.Native()); SP(); break; }
          case 4: ap.SetTarget(RangeAndRadial{o.a, Angle::Native(o.b)}, t.proj); break;
          case 5: B(ap.IsCloseToTarget(s, o.a)); SP(); break;
          case 6: B(ap.UpdateSampleNear(s, t.proj)); SP(); break;
          case 7: B(ap.UpdateSampleFar(s, t.proj)); SP(); break;
          case 8: {
            const unsigned j = o.i % t.pts.size();
            if (t.pts[j]->GetType() == TaskPointType::AAT) B(ap.Equals(*t.pts[j]));
            else std::printf("x");
            SP(); break; }
          }
          PR(ap.GetTarget()); SP();
          B(ap.IsTargetLocked()); SP();
          PR(ap.GetLocationRemaining()); SP();
        }
      }
    }

    else if (c == "w4c_advance") {
      w4_adv_ra = IB(); w4_adv_se = IB(); w4_adv_ast = IB();
      const unsigned nop = UI();
      struct AdvOp { unsigned op, tp, st; bool xe, xx; };
      std::vector<AdvOp> ops;
      for (unsigned i = 0; i < nop; ++i) {
        AdvOp o{};
        o.op = UI(); o.tp = UI(); o.st = UI(); o.xe = IB(); o.xx = IB();
        ops.push_back(o);
      }
      w4_adv = true; w4_ext = true;
      W4 t; w4_read(t);
      w4_ext = false; w4_adv = false;
      SmartTaskAdvance adv;
      for (const auto &o : ops) {
        switch (o.op) {
        case 1: adv.SetArmed(false); break;
        case 2: adv.SetArmed(true); break;
        case 3: B(adv.ToggleArmed()); SP(); break;
        case 4: adv.Reset(); break;
        default: break;
        }
        if (o.tp >= t.pts.size() || o.st >= t.st.size()) {
          std::printf("skip ");
          continue;
        }
        B(adv.CheckReadyToAdvance(*t.pts[o.tp], t.st[o.st], o.xe, o.xx)); SP();
        U(static_cast<unsigned>(adv.GetState())); SP();
        B(adv.IsArmed()); SP();
        B(adv.NeedToArm()); SP();
      }
    }

    else if (c == "w4c_isoline") {
      const unsigned ci = UI();
      const double xa = N(), xb = N(), tf = N();
      const unsigned nt = UI();
      std::vector<double> ts;
      for (unsigned i = 0; i < nt; ++i) ts.push_back(N());
      w4_ext = true;
      W4 t; w4_read(t);
      w4_ext = false;
      if (t.pts.size() < 3 || ci == 0 || ci + 1 >= t.pts.size() ||
          t.pts[ci]->GetType() != TaskPointType::AAT) {
        std::printf("skip ");
      } else {
        AATPoint &ap = static_cast<AATPoint &>(*t.pts[ci]);
        AATIsolineSegment seg(ap, t.proj);
        B(seg.IsValid()); SP();
        D(seg.t_up); SP(); D(seg.t_down); SP();
        for (double tv : ts) { PR(seg.Parametric(tv)); SP(); }
        const GeoEllipse ell(ap.GetPrevious()->GetLocationRemaining(),
                             ap.GetNext()->GetLocationRemaining(),
                             ap.GetTargetLocation(), t.proj);
        IsolineCrossingFinder icf(ap, ell, xa, xb);
        D(icf.f(tf)); SP();
        D(icf.solve()); SP();
      }
    }

    else if (c == "tmctrav") {
      W4 t; w4_read(t);
      W4List tl(t.pts);
      TaskMacCreadyTravelled tm(tl.begin(), t.active, t.gset, t.gp);
      for (const auto &s : t.st) {
        GR(tm.glide_solution(s)); SP();
        GR(tm.get_active_solution()); SP();
      }
    }

    else if (c == "tmctot") {
      const double tr = N();
      W4 t; w4_read(t);
      W4List tl(t.pts);
      TaskMacCreadyTotal tm(tl.begin(), tl.end(), t.active, t.gset, t.gp);
      for (const auto &s : t.st) {
        GR(tm.glide_solution(s)); SP();
        GR(tm.get_active_solution()); SP();
        D(tm.effective_distance(FloatDuration{tr})); SP();
        D(tm.effective_leg_distance(FloatDuration{tr})); SP();
      }
    }

    else if (c == "taskbestmc") {
      const double mcmin = N(), mc0 = N();
      const bool single = IB();
      W4 t; w4_read(t);
      W4List tl(t.pts);
      for (const auto &s : t.st) {
        if (single) {
          TaskBestMc b1(*t.pts[t.active], s, t.gset, t.gp);
          D(b1.search(mc0)); SP();
          TaskBestMc b2(*t.pts[t.active], s, t.gset, t.gp);
          double r = 0; const bool ok = b2.search(mc0, r);
          B(ok); SP(); D(r); SP();
        } else {
          TaskBestMc b1(tl, t.active, s, t.gset, t.gp, mcmin);
          D(b1.search(mc0)); SP();
          TaskBestMc b2(tl, t.active, s, t.gset, t.gp, mcmin);
          double r = 0; const bool ok = b2.search(mc0, r);
          B(ok); SP(); D(r); SP();
        }
      }
    }

    else if (c == "taskglidereq") {
      const double s0 = N();
      const bool single = IB();
      W4 t; w4_read(t);
      W4List tl(t.pts);
      for (const auto &s : t.st) {
        if (single) {
          TaskGlideRequired g(*t.pts[t.active], s, t.gset, t.gp);
          D(g.search(s0)); SP();
        } else {
          TaskGlideRequired g(tl, t.active, s, t.gset, t.gp);
          D(g.search(s0)); SP();
        }
      }
    }

    else if (c == "taskeffmc") {
      const double x0 = N();
      W4 t; w4_read(t);
      W4List tl(t.pts);
      for (const auto &s : t.st) {
        TaskEffectiveMacCready e(tl, t.active, s, t.gset, t.gp);
        D(e.search(x0)); SP();
      }
    }

    else if (c == "taskcruiseeff") {
      const double x0 = N();
      W4 t; w4_read(t);
      W4List tl(t.pts);
      for (const auto &s : t.st) {
        TaskCruiseEfficiency e(tl, t.active, s, t.gset, t.gp);
        D(e.search(x0)); SP();
      }
    }

    else if (c == "taskdijkstra") {
      const bool is_min = IB();
      const unsigned n = UI();
      static SearchPointVector bs[32];
      for (unsigned i = 0; i < 32; ++i) bs[i].clear();
      for (unsigned i = 0; i < n; ++i) {
        const unsigned m = UI();
        for (unsigned j = 0; j < m; ++j) bs[i].emplace_back(GP());
      }
      const bool hasloc = IB();
      const GeoPoint lp = GP();
      bool ok;
      unsigned sol[32] = {0};
      if (is_min) {
        TaskDijkstraMin dj;
        dj.SetTaskSize(n);
        for (unsigned i = 0; i < n; ++i) dj.SetBoundary(i, bs[i]);
        ok = dj.DistanceMin(hasloc ? SearchPoint(lp) : SearchPoint(GeoPoint::Invalid()));
        for (unsigned i = 0; ok && i < n; ++i) sol[i] = dj.solution[i];
        B(ok);
        for (unsigned i = 0; ok && i < n; ++i) {
          SP(); U(sol[i]); SP(); PR(dj.GetSolution(i).GetLocation());
        }
      } else {
        TaskDijkstraMax dj;
        dj.SetTaskSize(n);
        for (unsigned i = 0; i < n; ++i) dj.SetBoundary(i, bs[i]);
        ok = dj.DistanceMax();
        for (unsigned i = 0; ok && i < n; ++i) sol[i] = dj.solution[i];
        B(ok);
        for (unsigned i = 0; ok && i < n; ++i) {
          SP(); U(sol[i]); SP(); PR(dj.GetSolution(i).GetLocation());
        }
      }
    }

    else if (c == "ot_build") {
      /* Aufgabe aufbauen, dann Bearbeitungen: {op idx kind lon lat rad}*nops mit op 0=Append 1=Insert 2=Replace 3=Remove 4=SetActive 5=Relocate */
      OtTask r; ot_read(r);
      OtOut o;
      ot_summary(o, *r.task);
      const unsigned nops = UI();
      bool clr = false; /* cova9: force_full_update sicher geloescht */
      for (unsigned i = 0; i < nops; ++i) {
        const unsigned op = UI(), idx = UI(), kind = UI();
        const GeoPoint pp = GP();
        const double rad = N();
        bool ok = false;
        const unsigned id = 100 + i;
        bool op14_done = false;
        /* cova13: kind-Bit 32 bei Op 0-3 = danach KEIN UpdateGeometry (Append/Replace/Remove ohne Geometrie) */
        if (op <= 3 && (kind & 32)) op14_done = true;
        if (op == 0 || op == 1 || op == 2) {
          const TaskPointType type = (kind & 8) ? TaskPointType::START : ((kind & 16) ? TaskPointType::FINISH
                                     : ((kind & 1) ? TaskPointType::AAT : TaskPointType::AST));
          auto np = make_leg_point(pp, rad, id, type, r.tb, r.settings, kind);
          if (op == 0) ok = r.task->Append(*np);
          else if (op == 1) ok = r.task->Insert(*np, idx);
          else ok = r.task->Replace(*np, idx);
        } else if (op == 3) ok = r.task->Remove(idx);
        else if (op == 4) { r.task->SetActiveTaskPoint(idx); ok = true; }
        else if (op == 5) ok = r.task->Relocate(idx, make_wp(pp, id));
        else if (op == 6 || op == 7) {
          auto np = make_leg_point(pp, rad, id, TaskPointType::START, r.tb, r.settings, kind);
          ok = op == 6 ? r.task->AppendOptionalStart(*np) : r.task->ReplaceOptionalStart(*np, idx);
        } else if (op == 8) ok = r.task->RemoveOptionalStart(idx);
        else if (op == 9) ok = r.task->RelocateOptionalStart(idx, make_wp(pp, id));
        else if (op == 10) { r.task->RotateOptionalStarts(); ok = true; }
        else if (op == 11) { r.task->Clear(); ok = true; }
        else if (op == 12) { r.task->RemoveAllPoints(); ok = true; }
        else if (op == 13) {
          const unsigned nk = idx % 3;
          const std::string nm = nk == 0 ? std::string("x") : nk == 1 ? std::string(70, 'a') : [] { std::string s; for (int q = 0; q < 40; ++q) s += "\xC3\xA4"; return s; }();
          r.task->SetName(nm);
          o.u(strlen(r.task->GetName().c_str()));
          unsigned sum = 0;
          for (const char *q = r.task->GetName().c_str(); *q; ++q) sum = sum * 31 + (unsigned char)*q;
          o.u(sum);
          r.task->ClearName(); ok = true;
        }
        else if (op == 14) {
          /* cova9: Update ohne anschliessendes UpdateGeometry. kind&1: Ort ungueltig. Leere Aufgabe nur mit ungueltigem Ort
             (gueltiger Ort -> CheckTransitions mit veraltetem taskpoint_start, OrderedTask.cpp:463 = UB) und nur nach einem
             Update ohne UpdateGeometry davor (sonst force_full_update -> ScanDistanceMax auf leerer Aufgabe = UB) */
          AircraftState st{}; st.g_load = 1;
          st.time = TimeStamp{FloatDuration{1000.0 + id}};
          st.location = (kind & 1) ? GeoPoint::Invalid() : pp;
          st.altitude = rad; st.ground_speed = 30; st.true_airspeed = 30; st.flying = true;
          const bool skip = r.task->TaskSize() == 0;
          ok = skip ? false : r.task->Update(st, st, r.gp);
          if (!skip) ot_stats(o, r.task->GetStats());
          op14_done = true;
          if (!skip) clr = true;
        }
        o.b(ok);
        if (!op14_done) { if (r.task->TaskSize() > 0 || op == 4 || op == 11 || op == 12) clr = false; r.task->UpdateGeometry(); }
        ot_summary(o, *r.task);
        if (r.task->TaskSize() > 0) {
          o.d(r.task->GetTaskPoint(0).GetLocation().longitude.Native());
          o.d(r.task->GetTaskPoint(r.task->TaskSize() - 1).GetLocation().latitude.Native());
        }
      }
      std::printf("%s", o.s.c_str());
    }

    else if (c == "ot_prot") {
      /* geschuetzte AbstractTask-Funktionen ueber Test-Unterklasse, auch bei leerer Aufgabe */
      OtTask r; ot_read(r);
      OtOut o;
      const unsigned mode = UI();
      if (mode == 1) r.task->RemoveAllPoints();
      r.task->UpdateGeometry();
      const AircraftState st = ot_state();
      const GeoPoint reference = st.location;
      auto &x = *r.task;
      o.d(x.CalcGradient(st));
      o.d(x.ScanTotalStartTime().ToDuration().count());
      o.d(x.ScanLegStartTime().ToDuration().count());
      o.d(x.ScanDistanceNominal());
      o.d(x.ScanDistancePlanned());
      o.d(x.ScanDistanceRemaining(reference));
      o.d(x.ScanDistanceScored(reference));
      o.d(x.ScanDistanceTravelled(reference));
      /* UB im Original: ScanDistanceMin(full) auf leerer Aufgabe stuerzt ab -> dort nur ScanDistanceMax */
      if (r.task->TaskSize() > 0) {
        double dmin = 0, dmax = 0;
        x.ScanDistanceMinMax(reference, true, &dmin, &dmax);
        o.d(dmin); o.d(dmax);
      } else {
        o.d(x.ScanDistanceMax());
      }
      o.d(x.ScanDistanceMaxTotal());
      {
        /* w25: UpdateSummary (OrderedTask.cpp:1495-1519) mit undefinierter remaining/planned. TaskManager::Update setzt beide
           vorher selbst, deshalb direkter Aufruf; die Statistik ist hier frisch zurueckgesetzt (-1). p nur nach update()
           ausgeben (sonst im Original uninitialisiert). Reihenfolge: beide -1, nur planned, nur remaining, beide, wieder beide -1 */
        const double dp = 1000.0 + x.ScanDistancePlanned();
        const double dist[5][2] = {{-1, -1}, {-1, dp}, {500, -1}, {500, dp}, {-1, -1}};
        auto &total = x.stats.total;
        const double alt_r = total.remaining.GetDistance(), alt_p = total.planned.GetDistance();
        for (const auto &k : dist) {
          total.remaining.SetDistance(k[0]);
          total.planned.SetDistance(k[1]);
          TaskSummary sum;
          x.UpdateSummary(sum);
          o.d(sum.p_remaining); o.d(sum.active); o.d(sum.pts.size());
          for (const auto &pt : sum.pts) {
            o.d(pt.d_planned); o.b(pt.achieved);
            if (k[0] >= 0 && k[1] >= 0) o.d(pt.p);
          }
        }
        total.remaining.SetDistance(alt_r);
        total.planned.SetDistance(alt_p);
      }
      if (r.task->TaskSize() > 0) {
        /* Original: CalcBestMC auf leerer Aufgabe = assert/UB -> nur nicht leer */
        double best = 0;
        o.b(x.CalcBestMC(st, r.gp, best));
        o.d(best);
        GlideResult t1, l1;
        t1.Reset(); l1.Reset();
        x.GlideSolutionRemaining(st, r.gp, t1, l1);
        ot_gr(o, t1); ot_gr(o, l1);
        GlideResult t2, l2;
        t2.Reset(); l2.Reset();
        x.GlideSolutionTravelled(st, r.gp, t2, l2);
        ot_gr(o, t2); ot_gr(o, l2);
      } else {
        /* w24: GlideSolutionPlanned auf leerer Aufgabe (OrderedTask.cpp:965-971, Reset aller vier Ergebnisse).
           Update auf leerer Aufgabe ist im Original UB, deshalb direkter Aufruf wie bei den uebrigen geschuetzten Funktionen */
        GlideResult tp, lp, sr;
        tp.Reset(); lp.Reset(); sr.Reset();
        DistanceStat te, le;
        te.Reset(); le.Reset();
        te.SetDistance(5.0); le.SetDistance(7.0);
        x.GlideSolutionPlanned(st, r.gp, tp, lp, te, le, sr, sr);
        ot_gr(o, tp); ot_gr(o, lp); ot_ds(o, te); ot_ds(o, le);
      }
      std::printf("%s", o.s.c_str());
    }

    else if (c == "ot_flight" || c == "ot_flight2") {
      /* mc ... n points | nidle nst {state}*nst : je Zustand Update(state,last) + nidle mal UpdateIdle, danach TaskStats
         ot_flight2: davor nopt {lon lat rad kind}*nopt Optional-Starts, mode (1 = RemoveAllPoints) */
      OtTask r; ot_read(r);
      OtOut o;
      if (c == "ot_flight2") {
        const unsigned nopt = UI();
        for (unsigned k = 0; k < nopt; ++k) {
          const GeoPoint pp = GP();
          const double rad = N();
          const unsigned kind = UI();
          auto np = make_leg_point(pp, rad, 300 + k, TaskPointType::START, r.tb, r.settings, kind);
          o.b(r.task->AppendOptionalStart(*np));
        }
        const unsigned mode = UI();
        if (mode == 1) {
          r.task->RemoveAllPoints();
          /* Original-UB: TaskLeg::vector_planned ist vor dem ersten Update nicht initialisiert und ueber
             current_leg.next_leg_vector sichtbar; Reset() setzt die Statistik definiert zurueck */
          r.task->Reset();
        }
        r.task->UpdateGeometry();
      }
      const unsigned nidle = UI();
      const unsigned active0 = UI();
      r.task->SetActiveTaskPoint(active0);
      const unsigned nst = UI();
      ot_summary(o, *r.task);
      AircraftState last{};
      for (unsigned i = 0; i < nst; ++i) {
        const AircraftState st = ot_state();
        if (i == 0) last = st;
        /* UB im Original: Update() auf leerer OrderedTask stuerzt ab -> auslassen */
        const bool upd = r.task->TaskSize() == 0 ? false : r.task->Update(st, last, r.gp);
        o.b(upd);
        /* UB im Original: ist der Start betreten, aber nicht verlassen, liest TaskMacCreadyTravelled
           den nur per ResetTime() initialisierten exited_state -> UpdateIdle dann auslassen */
        /* UB im Original: UpdateIdle auf leerer OrderedTask liest ScanDistanceMaxTotal ueber leere Punktliste -> auslassen */
        const bool ub_exit = r.task->TaskSize() == 0 || (r.task->GetPoint(0).HasEntered() && !r.task->GetPoint(0).HasExited());
        for (unsigned k = 0; k < nidle; ++k) o.b(ub_exit ? false : r.task->UpdateIdle(st, r.gp));
        ot_stats(o, r.task->GetStats());
        o.u(r.task->GetActiveTaskPointIndex());
        o.u(r.task->GetLastIntermediateAchieved()); /* cova7 */
        last = st;
      }
      std::printf("%s", o.s.c_str());
    }


    else if (c == "factory") {
      /* ftype nops {op idx ptype lon lat am}*nops : Factory-Operationen, danach je Schritt Zustand.
         op 0 Append 1 Insert 2 Replace 3 Remove 4 Swap 5 MutateTPs 6 AppendOptionalStart 7 SetFactory(idx)
            8 Append via CreateStart/Intermediate/Finish(wp) (ptype 0/1/2) 9 CheckAddFinish 10 RemoveExcess 11 MutateClosedFinish 12 Append CreatePoint(pt,wp,r,r,r) r=idx/100 13 Append Start mit SymmetricSectorZone(r) */
      OtTask r;
      const unsigned ft = UI();
      r.tb.SetDefaults();
      r.tb.task_type_default = static_cast<TaskFactoryType>(ft);
      r.settings.SetDefaults();
      r.task = std::make_unique<OrderedTask>(r.tb);
      r.task->SetOrderedTaskSettings(r.settings);
      OtOut o;
      fac_state(o, *r.task);
      const unsigned nops = UI();
      for (unsigned i = 0; i < nops; ++i) {
        const unsigned op = UI(), idx = UI(), pt = UI();
        const GeoPoint pp = GP();
        const bool am = IB();
        const unsigned id = 200 + i;
        AbstractTaskFactory &f = r.task->GetFactory();
        bool ok = false;
        if (op <= 2 || op == 6) {
          auto np = f.CreatePoint(static_cast<TaskPointFactoryType>(pt), make_wp(pp, id));
          if (op == 0) ok = f.Append(*np, am);
          else if (op == 1) ok = f.Insert(*np, idx, am);
          else if (op == 2) ok = f.Replace(*np, idx, am);
          else {
            auto sp = f.CreateStart(static_cast<TaskPointFactoryType>(pt), make_wp(pp, id));
            if (sp) ok = f.AppendOptionalStart(*sp, am);
          }
        } else if (op == 3) ok = f.Remove(idx, am);
        else if (op == 4) ok = f.Swap(idx, am);
        else if (op == 5) ok = f.MutateTPsToTaskType();
        else if (op == 7) { r.task->SetFactory(static_cast<TaskFactoryType>(idx)); ok = true; }
        else if (op == 8) {
          if (pt == 0) { auto np = f.CreateStart(make_wp(pp, id)); ok = f.Append(*np, am); }
          else if (pt == 1) { auto np = f.CreateIntermediate(make_wp(pp, id)); ok = f.Append(*np, am); }
          else { auto np = f.CreateFinish(make_wp(pp, id)); ok = f.Append(*np, am); }
        }
        else if (op == 9) ok = f.CheckAddFinish();
        else if (op == 10) ok = f.RemoveExcessTPsPerTaskType();
        else if (op == 14) { if (idx < r.task->TaskSize()) { f.Relocate(idx, make_wp(pp, id)); ok = true; } }
        else if (op == 15) ok = f.AppendOptionalStart(make_wp(pp, id));
        else if (op == 16) { auto np = f.CreateIntermediate(static_cast<TaskPointFactoryType>(pt), make_wp(pp, id)); if (np) ok = f.Append(*np, am); }
        else if (op == 17) { auto np = f.CreateFinish(static_cast<TaskPointFactoryType>(pt), make_wp(pp, id)); if (np) ok = f.Append(*np, am); }
        else if (op == 18) { f.UpdateStatsGeometry(); ok = true; }
        else if (op == 19) { f.UpdateGeometry(); ok = true; }
        else if (op == 20) { auto np = f.CreatePoint(static_cast<TaskPointFactoryType>(pt), make_wp(pp, id)); ok = f.AppendOptionalStart(*np, am); } /* cova7: Punkt beliebigen Typs als Zusatzstart */
        else if (op == 11) ok = f.MutateClosedFinishPerTaskType();
        else if (op == 13) { auto np = f.CreateStart(std::make_unique<SymmetricSectorZone>(pp, idx / 100.0), make_wp(pp, id)); ok = f.Append(*np, am); }
        else if (op == 12) { const double rr = idx / 100.0; auto np = f.CreatePoint(static_cast<TaskPointFactoryType>(pt), make_wp(pp, id), rr, rr, rr); ok = f.Append(*np, am); }
        o.b(ok);
        fac_state(o, *r.task);
      }
      std::printf("%s", o.s.c_str());
    }

    else if (c == "taskmgr" || c == "taskmgr2") {
      const bool two = (c == "taskmgr2");
      /* ot_read-Kopf | nops {kind args}*nops :
         0 Flug: nst nidle {state}*nst; 1 Abort; 2 Resume; 3 DoGoto lon lat id; 4 SetActiveTaskPoint idx;
         5 IncrementActiveTaskPoint off; 6 Reset; 7 Clone+Append+Commit lon lat rad kind;
         8 SetFactory ft; 9 Clone+Remove idx+Commit; 10 SetMode-Reset: ResetTask */
      OtTask r; ot_read(r);
      Waypoints wps;
      std::vector<WaypointPtr> wl;
      if (two) {
        const unsigned nw = UI();
        for (unsigned k = 0; k < nw; ++k) {
          const GeoPoint loc = GP();
          const unsigned ty = UI();
          const double elev = N();
          Waypoint w(loc);
          switch (ty & 31) {
          case 0: w.type = Waypoint::Type::NORMAL; break;
          case 1: w.type = Waypoint::Type::AIRFIELD; break;
          case 2: w.type = Waypoint::Type::OUTLANDING; break;
          default: w.type = Waypoint::Type::MOUNTAIN_TOP; break;
          }
          w.elevation = elev;
          w.has_elevation = true;
          w.name = (ty & 64) ? std::string() : ("w" + std::to_string(k + 1));
          wl.push_back(wps.Append(std::move(w)));
        }
        const unsigned home = UI();
        wps.Optimise();
        if (home) wps.SetHome(home);
      } else
      wps.Optimise();
      std::vector<std::unique_ptr<ThrTest>> tests;
      TaskManager tm(r.tb, wps);
      EvLog ev;
      tm.SetTaskEvents(ev);
      tm.SetGlidePolar(r.gp);
      tm.Reset(); /* CommonStats/TaskStats vor Reset uninitialisiert (UB) */
      OtOut o;
      o.b(tm.Commit(*r.task));
      const_cast<OrderedTask &>(tm.GetOrderedTask()).UpdateGeometry();
      /* Teilstrecken-Vektor neuer Strecken ist im Original uninitialisiert (UB): einmal scannen */
      const_cast<OrderedTask &>(tm.GetOrderedTask()).ScanDistancePlanned();
      tm_state(o, tm, ev);
      const unsigned nops = UI();
      AircraftState last{};
      bool have_last = false;
      for (unsigned i = 0; i < nops; ++i) {
        const unsigned kind = UI();
        o.u(kind);
        if (kind == 0) {
          const unsigned nst = UI(), nidle = UI();
          /* vor dem ersten Update ist der Teilstrecken-Vektor neuer Strecken im Original uninitialisiert (UB): einmal scannen */
          if (!have_last) const_cast<OrderedTask &>(tm.GetOrderedTask()).ScanDistancePlanned();
          for (unsigned k = 0; k < nst; ++k) {
            const AircraftState st = ot_state();
            if (!have_last) { last = st; have_last = true; }
            o.b(tm.Update(st, last));
            const OrderedTask &ot = tm.GetOrderedTask();
            const bool ub_exit = ot.TaskSize() == 0 || (ot.GetPoint(0).HasEntered() && !ot.GetPoint(0).HasExited());
            for (unsigned m = 0; m < nidle; ++m) o.b((ub_exit || !st.location.IsValid()) ? false : tm.UpdateIdle(st)); /* ungueltiger Ort: Original bricht in GlideState::Remaining per assert ab */
            last = st;
            tm_state(o, tm, ev);
          }
          continue;
        }
        else if (kind == 1) tm.Abort();
        else if (kind == 2) tm.Resume();
        else if (kind == 3) { const GeoPoint pp = GP(); const unsigned id = UI(); o.b(tm.DoGoto(make_wp(pp, id))); }
        else if (kind == 4) tm.SetActiveTaskPoint(UI());
        else if (kind == 5) tm.IncrementActiveTaskPoint((int)std::stol(t[ti++]));
        else if (kind == 6) tm.Reset();
        else if (kind == 7) {
          const GeoPoint pp = GP(); const double rad = N(); const unsigned k2 = UI();
          auto cl = tm.Clone(r.tb);
          const unsigned sz = cl->TaskSize();
          const TaskPointType ty = (k2 & 8) ? TaskPointType::START : ((k2 & 16) ? TaskPointType::FINISH
                                    : ((k2 & 1) ? TaskPointType::AAT : TaskPointType::AST));
          auto np = make_leg_point(pp, rad, 300 + i, ty, r.tb, r.settings, k2);
          bool ok = cl->Append(*np);
          cl->UpdateGeometry();
          o.b(ok); o.u(sz);
          o.b(tm.Commit(*cl));
        }
        else if (kind == 8) tm.SetFactory(static_cast<TaskFactoryType>(UI()));
        else if (kind == 9) {
          auto cl = tm.Clone(r.tb);
          const bool ok = cl->Remove(UI());
          cl->UpdateGeometry();
          o.b(ok);
          o.b(tm.Commit(*cl));
        }
        else if (kind == 10) tm.ResetTask();
        else if (kind == 11) { r.gp.SetMC(N()); tm.SetGlidePolar(r.gp); }
        else if (kind == 12) {
          const unsigned id = UI();
          WaypointPtr w;
          for (const auto &p : wl) if (p->id == id) w = p;
          if (w) o.b(tm.DoGoto(std::move(w))); else o.b(false);
        }
        else if (kind == 13) { const GeoPoint pp = GP(); const double alt = N(); tm.TakeoffAutotask(pp, alt); }
        else if (kind == 14) { const unsigned idx = UI(); const GeoPoint pp = GP(); const bool ov = IB(); o.b(tm.SetTarget(idx, pp, ov)); }
        else if (kind == 15) { const unsigned idx = UI(); const double range = N(); const double rad = N(); o.b(tm.SetTarget(idx, RangeAndRadial{range, Angle::Native(rad)})); }
        else if (kind == 16) { const unsigned idx = UI(); const bool lk = IB(); o.b(tm.TargetLock(idx, lk)); }
        else if (kind == 17) {
          const double thr = N();
          if (thr > 1.0e9) tm.SetIntersectionTest(nullptr);
          else { tests.push_back(std::make_unique<ThrTest>(thr)); tm.SetIntersectionTest(tests.back().get()); }
        }
        else if (kind == 18) {
          const_cast<OrderedTask &>(tm.GetOrderedTask()).CheckDuplicateWaypoints(wps);
          const OrderedTask &ot = tm.GetOrderedTask();
          for (unsigned i = 0; i < ot.TaskSize(); ++i) o.u(ot.GetPoint(i).GetWaypoint().id);
          o.u(wps.size());
        }
        else if (kind == 19) {
          const AircraftState st = ot_state(); const double fb = N();
          o.b(tm.UpdateAutoMC(st, fb));
          o.d(tm.GetGlidePolar().GetMC());
        }
        else if (kind == 20) {
          TaskBehaviour tb2 = r.tb;
          tb2.auto_mc_mode = static_cast<TaskBehaviour::AutoMCMode>(UI() % 3);
          tb2.safety_mc = N();
          tb2.route_planner.reach_polar_mode = (UI() & 1) ? RoutePlannerConfig::Polar::SAFETY : RoutePlannerConfig::Polar::TASK;
          tb2.auto_mc = UI() & 1;
          tb2.abort_task_mode = static_cast<AbortTaskMode>(UI() % 3);
          tm.SetTaskBehaviour(tb2);
          r.tb = tb2;
        }
        else if (kind == 21) { r.settings.start_constraints.max_speed = N(); r.settings.aat_min_time = std::chrono::duration<unsigned>(UI()); r.settings.start_constraints.max_height_ref = (UI() & 1) ? AltitudeReference::AGL : AltitudeReference::MSL; { const unsigned pm = UI() % 3; r.settings.start_constraints.pev_open = pm == 1 ? 4102444800 : 0; r.settings.start_constraints.pev_closed = pm == 2 ? 1 : 0; } tm.SetOrderedTaskSettings(r.settings); }
        else if (kind == 26) { const unsigned m = UI(); tm.SetMode(m == 0 ? TaskType::NONE : m == 1 ? TaskType::ORDERED : m == 2 ? TaskType::ABORT : TaskType::GOTO); o.u((unsigned)tm.GetMode()); }
        else if (kind == 28) { TaskBehaviour tb2 = r.tb; tb2.goto_nonlandable = UI() & 1; tm.SetTaskBehaviour(tb2); r.tb = tb2; }
        else if (kind == 30) { auto &ta = tm.SetTaskAdvance(); ta.SetArmed(UI() & 1); o.b(ta.IsArmed()); o.u((unsigned)ta.GetState()); }
        else if (kind == 31) {
          const AircraftState st = ot_state(); const GeoPoint rf = GP();
          AbstractTask *at = const_cast<AbstractTask *>(tm.GetActiveTask());
          if (at && !st.location.IsValid()) o.u(7778); /* Original: assert(aircraft.location.IsValid()) */
          else if (at) {
            double best = 0;
            o.b(at->CalcBestMC(st, r.gp, best)); o.d(best);
            o.d(at->CalcRequiredGlide(st, r.gp));
            o.d(at->ScanDistanceNominal()); o.d(at->ScanDistancePlanned());
            o.d(at->ScanDistanceRemaining(rf)); o.d(at->ScanDistanceScored(rf)); o.d(at->ScanDistanceTravelled(rf));
          } else o.u(7777);
        }
        else if (kind == 32) {
          const int off = (int)UI() - 1; /* w18: GotoTask ohne Punkt abfragen */
          const GotoTask &gt = *tm.goto_task;
          o.u(gt.TaskSize()); o.b(gt.IsValidTaskPoint(off)); o.b(gt.IsValidTaskPoint(0));
        }
        else if (kind == 33) { /* w21: reines AbortTask (Haken von AbortTask selbst, ohne AlternateTask) */
          const unsigned nst = UI(), mode = UI();
          AbortTask at(r.tb, wps);
          at.SetActive((mode & 1) != 0);
          at.Reset();
          for (unsigned k = 0; k < nst; ++k) {
            const AircraftState st = ot_state();
            if (!st.location.IsValid()) { o.u(7779); continue; } /* Original: assert(state.location.IsValid()) */
            o.b(at.UpdateSample(st, r.gp, (mode & 2) != 0));
            o.u(at.TaskSize()); o.u(at.GetActiveIndex()); o.b(at.HasReachableLandable());
            for (unsigned q = 0; q < at.TaskSize(); ++q) { o.u(at.GetAlternate(q).GetWaypointPtr()->id); ot_gr(o, at.task_points[q].solution); }
            const TaskWaypoint *ap = at.GetActiveTaskPoint();
            o.b(ap != nullptr); if (ap) o.u(ap->GetWaypoint().id);
          }
          at.Reset();
          o.u(at.TaskSize()); o.b(at.HasReachableLandable()); o.b(at.GetActiveTaskPoint() != nullptr);
        }
        else if (kind == 29) { TaskBehaviour tb2 = r.tb; tb2.optimise_targets_margin = std::chrono::duration<unsigned>(UI()); tm.SetTaskBehaviour(tb2); r.tb = tb2; }
        else if (kind == 27) { tm.SetGlidePolar(GlidePolar::Invalid()); }
        else if (kind == 25) {
          const GeoPoint pp = GP(); const double rad = N(); const unsigned k2 = UI(); const unsigned sub = UI(); const unsigned idx = UI();
          auto cl = tm.Clone(r.tb);
          auto np = make_leg_point(pp, rad, 300 + i, TaskPointType::START, r.tb, r.settings, k2 | 8);
          bool ok = false;
          if (sub == 0) ok = cl->AppendOptionalStart(*np);
          else if (sub == 1) ok = cl->ReplaceOptionalStart(*np, idx);
          else if (sub == 4) {
            ok = cl->AppendOptionalStart(*np);
            auto np2 = make_leg_point(pp, rad, 300 + i, TaskPointType::START, r.tb, r.settings, k2 | 8);
            if (cl->GetOptionalStartPointCount() > 0) ok = cl->ReplaceOptionalStart(*np2, cl->GetOptionalStartPointCount() - 1) && ok;
          }
          else if (sub == 2) ok = cl->RemoveOptionalStart(idx);
          else { cl->RotateOptionalStarts(); ok = true; }
          cl->UpdateGeometry();
          o.b(ok);
          o.b(tm.Commit(*cl));
        }
        else if (kind == 24) {
          auto cl = tm.Clone(r.tb);
          while (cl->TaskSize() > 0) cl->Remove(0);
          o.b(tm.Commit(*cl));
        }
        else if (kind == 23) {
          const unsigned idx = UI(); const double mag = N();
          bool go = true;
          if (tm.GetMode() == TaskType::ORDERED && idx < tm.GetOrderedTask().TaskSize()) {
            const ObservationZonePoint &z = tm.GetOrderedTask().GetPoint(idx).GetObservationZone();
            double sz = fac_oz_size(z);
            if (z.GetShape() == ObservationZone::Shape::LINE) sz /= 2;
            go = sz > 0 && RP_ok(z, sz, mag);
          } else {
            /* Original: Nullzeiger-Zugriff ohne aktiven Punkt (UB) */
            const AbstractTask *at = tm.GetActiveTask();
            go = !at || at->GetActiveTaskPoint() != nullptr; /* cova7: at == nullptr wohldefiniert (Invalid) */
          }
          if (go) { const GeoPoint g = tm.RandomPointInTask(idx, mag); o.d(g.longitude.Native()); o.d(g.latitude.Native()); }
          else o.u(7777);
        }
        else if (kind == 22) {
          const unsigned idx = UI();
          o.b(tm.IsMode(TaskType::NONE)); o.b(tm.IsMode(TaskType::ORDERED));
          o.b(tm.IsMode(TaskType::ABORT)); o.b(tm.IsMode(TaskType::GOTO));
          o.b(tm.GetActiveTask() != nullptr);
          o.d(tm.GetGlidePolar().GetMC()); o.d(tm.GetSafetyPolar().GetMC()); o.d(tm.GetReachPolar().GetMC());
          o.u((unsigned)tm.GetOrderedTask().GetFactoryType());
          if (tm.GetOrderedTask().TaskSize() > 0) { /* Original: GetAATTaskPoint auf leerer Aufgabe liest ausserhalb (UB) */
            const GeoPoint lt = tm.GetLocationTarget(idx);
            o.d(lt.longitude.Native()); o.d(lt.latitude.Native());
            o.b(tm.TargetIsLocked(idx));
          }
        }
        if (tm.GetOrderedTask().TaskSize() > 0) const_cast<OrderedTask &>(tm.GetOrderedTask()).UpdateGeometry(); /* C++ liest vector_planned vor erstem Scan uninitialisiert */
        tm_state(o, tm, ev);
      }
      std::printf("%s", o.s.c_str());
    }

    else {
      std::printf("UNKNOWN");
    }
    std::printf("\n");
  }
}
