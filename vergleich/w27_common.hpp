// Gemeinsames der w27-Treiber: Ausgabe (aus drv_engine_task.cpp), Gelände (aus drv_k13_glide.cpp), Eingabe.
#pragma once
#include "Engine/Task/TaskManager.hpp"
#include "Engine/Task/Ordered/OrderedTask.hpp"
#include "Engine/Task/Ordered/Points/AATPoint.hpp"
#include "Engine/Task/Ordered/Points/StartPoint.hpp"
#include "Engine/Task/Ordered/Points/FinishPoint.hpp"
#include "Engine/Task/Ordered/Points/IntermediatePoint.hpp"
#include "Engine/Task/Factory/AbstractTaskFactory.hpp"
#include "Engine/Task/Factory/TaskFactoryType.hpp"
#include "Engine/Task/Unordered/AbortTask.hpp"
#include "Engine/Task/Unordered/AlternateTask.hpp"
#include "Engine/Task/TaskEvents.hpp"
#include "Engine/Task/Stats/TaskStats.hpp"
#include "Engine/Task/Stats/CommonStats.hpp"
#include "Engine/Waypoint/Waypoints.hpp"
#include "Engine/Waypoint/Waypoint.hpp"
#include "Engine/Airspace/Airspaces.hpp"
#include "Engine/GlideSolvers/GlidePolar.hpp"
#include "Engine/Navigation/Aircraft.hpp"
#include "Terrain/RasterTerrain.hpp"
#include "Terrain/RasterMap.hpp"
#include "Terrain/jasper/jas_seq.h"
#include "Geo/GeoPoint.hpp"
#include "Geo/SpeedVector.hpp"
#include "Geo/GeoVector.hpp"
#include "Math/Angle.hpp"
#include <cmath>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <iostream>
#include <memory>
#include <sstream>
#include <string>
#include <vector>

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

// ---- Gelaende: echte RasterMap mit synthetisch gefuellten Kacheln (wie drv_route.cpp, Spiegel engine_route/src/terrain.rs::synthetic_height)
static int64_t md(int64_t a, int64_t m) { return ((a % m) + m) % m; }
static int64_t tri(int64_t a, int64_t p) { return md(a, 2 * p) - p; }
static int16_t synth_height(int64_t x, int64_t y, unsigned mode) {
  if ((mode & 1) && md((x / 6) * 7 + (y / 6) * 3, 53) == 0) return -32768;
  if ((mode & 2) && md((x / 5) + (y / 9) * 2, 31) == 0) return -30500;
  int64_t h = 200 + std::llabs(tri(x + y / 2, 40)) * 12 + std::llabs(tri(y - x / 3, 25)) * 10 +
              std::llabs(tri(x * 2 + y * 3, 90)) * 3;
  return (int16_t)h;
}
static_assert(sizeof(jas_seqent_t) == 4, "jasper-Kopf des Treibers muss dem der Bibliothek entsprechen");
static void build_map(RasterMap &map, unsigned sx, unsigned sy, unsigned tsx, unsigned tsy, unsigned mask, unsigned mode,
                      double lon_min, double lon_max, double lat_min, double lat_max) {
  RasterTileCache &c = map.GetTileCache();
  unsigned ntx = sx / tsx, nty = sy / tsy;
  c.SetSize({sx, sy}, {(uint_least16_t)tsx, (uint_least16_t)tsy}, {ntx, nty});
  c.SetLatLonBounds(lon_min, lon_max, lat_min, lat_max);
  for (unsigned ty = 0; ty < nty; ++ty)
    for (unsigned tx = 0; tx < ntx; ++tx) {
      unsigned idx = ty * ntx + tx;
      std::vector<jas_seqent_t> data((size_t)tsx * tsy);
      std::vector<jas_seqent_t *> rows(tsy);
      for (unsigned y = 0; y < tsy; ++y) {
        rows[y] = &data[(size_t)y * tsx];
        for (unsigned x = 0; x < tsx; ++x) data[(size_t)y * tsx + x] = synth_height(tx * tsx + x, ty * tsy + y, mode);
      }
      jas_matrix m;
      std::memset(&m, 0, sizeof m);
      m.numrows_ = tsy;
      m.numcols_ = tsx;
      m.rows_ = rows.data();
      RasterLocation start(tx * tsx, ty * tsy), end((tx + 1) * tsx, (ty + 1) * tsy);
      c.PutOverviewTile(idx, start, end, m);
      if ((mask >> idx) & 1) {
        c.tiles.GetLinear(idx).SetRequest();
        c.PutTileData(idx, m);
      }
    }
  c.FinishTileUpdate();
  map.UpdateProjection();
}

struct Tok {
  std::istringstream is;
  explicit Tok(const std::string &line) : is(line) {}
  std::string s() { std::string x; is >> x; return x; }
  unsigned u() { return (unsigned)std::stoul(s()); }
  int i() { return std::stoi(s()); }
  double n() { const std::string x = s(); const uint64_t v = std::stoull(x, nullptr, 16); double d; std::memcpy(&d, &v, 8); return d; }
  GeoPoint geo() { const double lat = n(), lon = n(); return GeoPoint(Angle::Degrees(lon), Angle::Degrees(lat)); }
};

static void lies_wegpunkte(Tok &in, Waypoints &wps, unsigned n) {
  for (unsigned i = 0; i < n; ++i) {
    Waypoint w(in.geo());
    w.elevation = in.n();
    w.has_elevation = true;
    w.type = (Waypoint::Type)in.u();
    w.id = 0;
    w.flat_location = FlatGeoPoint(0, 0);
    wps.Append(std::move(w));
  }
  wps.Optimise();
}

static TaskFactoryType factory_type(unsigned k) {
  switch (k) {
  case 0: return TaskFactoryType::MAT;
  case 1: return TaskFactoryType::AAT;
  case 2: return TaskFactoryType::RACING;
  default: return TaskFactoryType::FAI_GENERAL;
  }
}

/* genullte Allokation: nicht initialisierte Felder des Originals sind so deterministisch */
template <class T, class... A> static T *mk_args(A &&...a) {
  void *p = ::operator new(sizeof(T));
  std::memset(p, 0, sizeof(T));
  return new (p) T(std::forward<A>(a)...);
}
