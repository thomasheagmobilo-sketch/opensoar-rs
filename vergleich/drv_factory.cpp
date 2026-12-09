// SPDX-License-Identifier: GPL-2.0-or-later
// Differenztest Engine/Task/Factory (w10a)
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
#include "Engine/Task/Factory/Constraints.hpp"
#include "Engine/Task/Factory/TaskFactoryType.hpp"
#include "Engine/Task/Factory/TaskPointFactoryType.hpp"
#include "Engine/Task/ObservationZones/AnnularSectorZone.hpp"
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
    /* TaskStats::reset() setzt distance_max_total nie (uninitialisiert, UB); bei Abort/Goto gilt nach einem Vollupdate max_total==nominal */
    if (tm.GetMode() != TaskType::ORDERED && ts.distance_max_total != ts.distance_nominal) ts.distance_max_total = 0;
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

/* ---- w10a: Fabriken (Engine/Task/Factory) ---- */
static TaskPointFactoryType PF(unsigned x) { return static_cast<TaskPointFactoryType>(x); }

static void pf_info(OtOut &o, AbstractTaskFactory &f, const OrderedTaskPoint &tp) {
  o.u((unsigned)tp.GetType());
  o.u((unsigned)f.GetType(tp));
  o.u((unsigned)tp.GetObservationZone().GetShape());
  o.d(fac_oz_size(tp.GetObservationZone()));
  o.u(tp.GetWaypoint().id);
  if (tp.GetType() == TaskPointType::START) {
    const StartPoint &sp = static_cast<const StartPoint &>(tp);
    o.b(sp.DoesRequireArm()); o.b(sp.GetScoreExit());
  }
}
template <class P> static void pf_opt(OtOut &o, AbstractTaskFactory &f, const P &np) {
  o.b(np != nullptr);
  if (np) pf_info(o, f, *np);
}

static void settings_out(OtOut &o, const OrderedTaskSettings &s) {
  o.u((unsigned)s.aat_min_time.count());
  o.d(s.start_constraints.max_speed);
  o.u(s.start_constraints.max_height);
  o.u((unsigned)s.start_constraints.max_height_ref);
  o.b(s.start_constraints.require_arm);
  o.b(s.start_constraints.score_exit);
  o.b(s.start_constraints.fai_finish);
  o.u(s.finish_constraints.min_height);
  o.u((unsigned)s.finish_constraints.min_height_ref);
  o.b(s.finish_constraints.fai_finish);
}

static void fac_info(OtOut &o, AbstractTaskFactory &f, double sa, double ta, double fa,
                     OrderedTaskSettings s) {
  const TaskFactoryConstraints &c = f.constraints;
  o.b(c.task_scored); o.b(c.fai_finish); o.b(c.homogeneous_tps); o.b(c.is_closed);
  o.b(c.start_requires_arm); o.u(c.min_points); o.u(c.max_points); o.b(c.IsFixedSize());
  o.u(fac_mask_types(f.start_types));
  o.u(fac_mask_types(f.intermediate_types));
  o.u(fac_mask_types(f.finish_types));
  unsigned ms = 0, mi = 0, mf = 0;
  for (unsigned k = 0; k < 19; ++k) {
    if (f.IsValidStartType(PF(k))) ms |= 1u << k;
    if (f.IsValidIntermediateType(PF(k))) mi |= 1u << k;
    if (f.IsValidFinishType(PF(k))) mf |= 1u << k;
  }
  o.u(ms); o.u(mi); o.u(mf);
  o.u((unsigned)f.GetDefaultStartType());
  o.u((unsigned)f.GetDefaultIntermediateType());
  o.u((unsigned)f.GetDefaultFinishType());
  for (unsigned k = 0; k < 19; k += 9) {
    double a = sa, b = ta, d = fa;
    f.GetPointDefaultSizes(PF(k), a, b, d);
    o.d(a); o.d(b); o.d(d);
  }
  f.UpdateOrderedTaskSettings(s);
  settings_out(o, s);
}

static const TaskBehaviour *g_tb = nullptr;
static void fac_extra(OtOut &o, OrderedTask &task) {
  AbstractTaskFactory &f = task.GetFactory();
  const unsigned n = task.TaskSize();
  for (unsigned pos = 0; pos <= n + 2; ++pos) {
    o.b(f.IsPositionStart(pos)); o.b(f.IsPositionIntermediate(pos)); o.b(f.IsPositionFinish(pos));
    o.b(f.ValidAbstractType(AbstractTaskFactory::POINT_START, pos));
    o.b(f.ValidAbstractType(AbstractTaskFactory::POINT_AST, pos));
    o.b(f.ValidAbstractType(AbstractTaskFactory::POINT_AAT, pos));
    o.b(f.ValidAbstractType(AbstractTaskFactory::POINT_FINISH, pos));
    o.u(fac_mask_types(f.GetValidIntermediateTypes(pos)));
  }
  for (unsigned i = 0; i < n; ++i) {
    const OrderedTaskPoint &tp = task.GetTaskPoint(i);
    o.u((unsigned)f.GetMutatedPointType(tp));
    unsigned m = 0;
    for (unsigned pos = 0; pos <= n + 1 && pos < 32; ++pos)
      if (f.IsValidType(tp, pos)) m |= 1u << pos;
    o.u(m);
  }
  for (unsigned k = 0; k < 9; ++k) {
    auto g = CreateTaskFactory(static_cast<TaskFactoryType>(k), task, *g_tb);
    o.u(fac_mask_set(g->Validate()));
    o.b(g->IsClosed()); o.b(g->IsUnique()); o.b(g->IsHomogeneous());
  }
}

static OrderedTaskSettings read_settings() {
  OrderedTaskSettings s;
  s.SetDefaults();
  s.aat_min_time = std::chrono::duration<unsigned>(UI());
  s.start_constraints.max_speed = N();
  s.start_constraints.max_height = UI();
  s.start_constraints.max_height_ref = static_cast<AltitudeReference>(UI());
  s.start_constraints.require_arm = IB();
  s.start_constraints.score_exit = IB();
  s.start_constraints.fai_finish = IB();
  s.finish_constraints.min_height = UI();
  s.finish_constraints.min_height_ref = static_cast<AltitudeReference>(UI());
  s.finish_constraints.fai_finish = IB();
  return s;
}

static void read_sd(OtTask &r, unsigned ft) {
  r.tb.SetDefaults();
  r.tb.task_type_default = static_cast<TaskFactoryType>(ft);
  r.tb.sector_defaults.start_type = PF(UI());
  r.tb.sector_defaults.turnpoint_type = PF(UI());
  r.tb.sector_defaults.finish_type = PF(UI());
  r.settings.SetDefaults();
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
    OtOut o;
    if (c == "ctor") {
      /* ft ft2 st tt fi sa ta fa settings(10) */
      OtTask r;
      const unsigned ft = UI(), ft2 = UI();
      read_sd(r, ft);
      const double sa = N(), ta = N(), fa = N();
      const OrderedTaskSettings s = read_settings();
      r.task = std::make_unique<OrderedTask>(r.tb);
      fac_info(o, r.task->GetFactory(), sa, ta, fa, s);
      auto g = CreateTaskFactory(static_cast<TaskFactoryType>(ft2), *r.task, r.tb);
      fac_info(o, *g, sa, ta, fa, s);
    } else if (c == "point") {
      /* ft ft2 st tt fi pt sr tr fr lon lat */
      OtTask r;
      const unsigned ft = UI(), ft2 = UI();
      read_sd(r, ft);
      const unsigned pt = UI();
      const double sr = N(), tr = N(), fr = N();
      const GeoPoint pp = GP();
      r.task = std::make_unique<OrderedTask>(r.tb);
      r.task->SetOrderedTaskSettings(r.settings);
      auto g = CreateTaskFactory(static_cast<TaskFactoryType>(ft2), *r.task, r.tb);
      AbstractTaskFactory &f = *g;
      pf_info(o, f, *f.CreatePoint(PF(pt), make_wp(pp, 7), sr, tr, fr));
      pf_info(o, f, *f.CreatePoint(PF(pt), make_wp(pp, 8)));
      pf_opt(o, f, f.CreateStart(PF(pt), make_wp(pp, 9)));
      pf_opt(o, f, f.CreateIntermediate(PF(pt), make_wp(pp, 10)));
      pf_opt(o, f, f.CreateFinish(PF(pt), make_wp(pp, 11)));
      pf_opt(o, f, f.CreateStart(make_wp(pp, 12)));
      pf_opt(o, f, f.CreateIntermediate(make_wp(pp, 13)));
      pf_opt(o, f, f.CreateFinish(make_wp(pp, 14)));
    } else if (c == "mutate") {
      /* ft ft2 pt sr tr fr lon lat */
      OtTask r;
      const unsigned ft = UI(), ft2 = UI(), pt = UI();
      r.tb.SetDefaults();
      r.tb.task_type_default = static_cast<TaskFactoryType>(ft);
      r.settings.SetDefaults();
      const double sr = N(), tr = N(), fr = N();
      const GeoPoint pp = GP();
      r.task = std::make_unique<OrderedTask>(r.tb);
      r.task->SetOrderedTaskSettings(r.settings);
      auto np = r.task->GetFactory().CreatePoint(PF(pt), make_wp(pp, 21), sr, tr, fr);
      auto g = CreateTaskFactory(static_cast<TaskFactoryType>(ft2), *r.task, r.tb);
      AbstractTaskFactory &f = *g;
      const TaskPointFactoryType mt = f.GetMutatedPointType(*np);
      o.u((unsigned)mt);
      pf_info(o, f, *f.CreateMutatedPoint(*np, mt));
      pf_info(o, f, *f.CreateMutatedPoint(*np, PF(pt)));
      unsigned m = 0;
      for (unsigned pos = 0; pos < 8; ++pos) if (f.IsValidType(*np, pos)) m |= 1u << pos;
      o.u(m);
    } else if (c == "ops") {
      /* ftype nops {op idx ptype lon lat am}*nops, Ops wie engine_task "factory" */
      OtTask r;
      const unsigned ft = UI();
      r.tb.SetDefaults();
      r.tb.task_type_default = static_cast<TaskFactoryType>(ft);
      r.settings.SetDefaults();
      r.task = std::make_unique<OrderedTask>(r.tb);
      r.task->SetOrderedTaskSettings(r.settings);
      g_tb = &r.tb;
      fac_state(o, *r.task);
      fac_extra(o, *r.task);
      const unsigned nops = UI();
      for (unsigned i = 0; i < nops; ++i) {
        const unsigned op = UI(), idx = UI(), pt = UI();
        const GeoPoint pp = GP();
        const bool am = IB();
        const unsigned id = 200 + i;
        AbstractTaskFactory &f = r.task->GetFactory();
        bool ok = false;
        if (op <= 2 || op == 6) {
          auto np = f.CreatePoint(PF(pt), make_wp(pp, id));
          if (op == 0) ok = f.Append(*np, am);
          else if (op == 1) ok = f.Insert(*np, idx, am);
          else if (op == 2) ok = f.Replace(*np, idx, am);
          else {
            auto sp = f.CreateStart(PF(pt), make_wp(pp, id));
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
        else if (op == 11) ok = f.MutateClosedFinishPerTaskType();
        else if (op == 12) { const double rr = idx / 100.0; auto np = f.CreatePoint(PF(pt), make_wp(pp, id), rr, rr, rr); ok = f.Append(*np, am); }
        else if (op == 13) { auto np = f.CreateStart(std::make_unique<SymmetricSectorZone>(pp, idx / 100.0), make_wp(pp, id)); ok = f.Append(*np, am); }
        else if (op == 14) { if (idx < r.task->TaskSize()) { f.Relocate(idx, make_wp(pp, id)); ok = true; } }
        else if (op == 15) ok = f.AppendOptionalStart(make_wp(pp, id));
        else if (op == 16) { auto np = f.CreateIntermediate(PF(pt), make_wp(pp, id)); if (np) ok = f.Append(*np, am); }
        else if (op == 17) { auto np = f.CreateFinish(PF(pt), make_wp(pp, id)); if (np) ok = f.Append(*np, am); }
        else if (op == 18) { f.UpdateStatsGeometry(); ok = true; }
        else if (op == 19) { f.UpdateGeometry(); ok = true; }
        else if (op == 20) { auto np = f.CreatePoint(PF(pt), make_wp(pp, id)); ok = f.AppendOptionalStart(*np, am); }
        o.b(ok);
        fac_state(o, *r.task);
        fac_extra(o, *r.task);
      }
    }
    std::printf("%s\n", o.s.c_str());
  }
  return 0;
}
