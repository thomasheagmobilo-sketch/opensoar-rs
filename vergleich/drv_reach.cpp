// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// drv_reach.cpp (tempo5): Reichweitenfaecher auf der ECHTEN RasterMap; Gegenstueck zu computer/src/bin/drv_reach.rs
// (dort ueber computer::route_planner_glue::RasterMapTerrain, also terrain_core statt des Ersatzgelaendes in engine_route).
#include <algorithm>
#include <bit>
#include <array>
#include <atomic>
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
#include <unordered_map>
#include <utility>
#include <vector>
#define private public
#define protected public
#include "Engine/GlideSolvers/GlidePolar.hpp"
#include "Engine/GlideSolvers/GlideSettings.hpp"
#include "Engine/Route/TerrainRoute.hpp"
#include "Engine/Route/ReachFan.hpp"
#include "Engine/Route/ReachResult.hpp"
#include "Engine/Route/FlatTriangleFanVisitor.hpp"
#include "Geo/GeoPoint.hpp"
#include "Geo/GeoBounds.hpp"
#include "Geo/SpeedVector.hpp"
#include "Math/Angle.hpp"
#include "Terrain/RasterMap.hpp"
#include "Terrain/jasper/jas_seq.h"
#undef protected
#undef private
#include <new>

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
// ---------------- Gelaende: echte RasterMap mit synthetisch gefuellten Kacheln ----------------
static int64_t md(int64_t a, int64_t m) { return ((a % m) + m) % m; }
static int64_t tri(int64_t a, int64_t p) { return md(a, 2 * p) - p; }
static int16_t synth_height(int64_t x, int64_t y, unsigned mode) {
  if ((mode & 1) && md((x / 6) * 7 + (y / 6) * 3, 53) == 0) return -32768;
  if ((mode & 2) && md((x / 5) + (y / 9) * 2, 31) == 0) return -30500;
  int64_t h = 200 + std::llabs(tri(x + y / 2, 40)) * 12 + std::llabs(tri(y - x / 3, 25)) * 10 +
              std::llabs(tri(x * 2 + y * 3, 90)) * 3;
  return (int16_t)h;
}
static_assert(sizeof(jas_seqent_t) == 4, "jasper-Kopf des Treibers muss dem der Bibliothek entsprechen (-I src/Terrain, JAS_ENABLE_32BIT)");
static std::unique_ptr<RasterMap> tmap;

static void build_map(unsigned sx, unsigned sy, unsigned tsx, unsigned tsy, unsigned mask, unsigned mode,
                      double lon_min, double lon_max, double lat_min, double lat_max) {
  tmap = std::make_unique<RasterMap>();
  RasterTileCache &c = tmap->GetTileCache();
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
      if ((mask >> (idx & 31)) & 1) {
        c.tiles.GetLinear(idx).SetRequest();
        c.PutTileData(idx, m);
      }
    }
  c.FinishTileUpdate();
  tmap->UpdateProjection();
}
static const RasterMap *terr() { return tmap ? tmap.get() : nullptr; }

// ---------------- Kontext ----------------
struct Ctx {
  GlideSettings gs;
  GlidePolar polar{0, 1, 0};
  GlidePolar safety{0, 1, 0};
  SpeedVector wind;
  RoutePlannerConfig cfg;
};
static Ctx read_ctx() {
  Ctx c;
  c.gs.SetDefaults();
  c.gs.predict_wind_drift = I() != 0;
  double mc = N(), bugs = N(), ballast = N(), smc = N();
  c.polar = GlidePolar(0, bugs, ballast);
  c.polar.SetMC(mc);
  c.safety = GlidePolar(0, bugs, ballast);
  c.safety.SetMC(smc);
  double wb = N(), wn = N();
  c.wind = SpeedVector(Angle::Native(wb), wn);
  c.cfg.SetDefaults();
  c.cfg.mode = (RoutePlannerConfig::Mode)I();
  c.cfg.allow_climb = I() != 0;
  c.cfg.use_ceiling = I() != 0;
  c.cfg.safety_height_terrain = N();
  c.cfg.reach_calc_mode = (RoutePlannerConfig::ReachMode)I();
  c.cfg.reach_polar_mode = (RoutePlannerConfig::Polar)I();
  return c;
}

template <class T> static T &zeroed_new() { void *p = ::operator new(sizeof(T)); std::memset(p, 0, sizeof(T)); return *new (p) T; }  // Speicher vorher nullen (Treiberfestlegung, siehe oben)

struct FanPrinter : FlatTriangleFanVisitor {
  void VisitFan(FlatGeoPoint origin, std::span<const FlatGeoPoint> fan) noexcept override {
    std::printf("fan %d %d %zu", origin.x, origin.y, fan.size());
    for (auto &p : fan) std::printf(" %d %d", p.x, p.y);
    std::printf(" ");
  }
};
struct FanSum : FlatTriangleFanVisitor {
  uint64_t v = 0;
  void VisitFan(FlatGeoPoint origin, std::span<const FlatGeoPoint> fan) noexcept override {
    v = v * 31 + (uint64_t)(int64_t)origin.x + (uint64_t)(int64_t)origin.y * 7 + fan.size();
    for (auto &p : fan) v = v * 31 + (uint64_t)(int64_t)p.x * 3 + (uint64_t)(int64_t)p.y;
  }
};

// bench <art> <wiederholungen> <nops>: solvegen/solve/straight je Faecherberechnung, arrivebase/arrive je Zielabfrage
static void bench() {
  const std::string w = S(); const unsigned reps = (unsigned)std::max(1, I()); const uint64_t nops = std::stoull(S());
  std::vector<double> times; uint64_t sink = 0;
  const bool arrive = w == "arrive" || w == "arrivebase";
  const GeoBounds bb = tmap->GetTileCache().GetBounds();
  const double w0 = bb.GetWest().Native(), s0 = bb.GetSouth().Native();
  const double dx = bb.GetEast().Native() - w0, dy = bb.GetNorth().Native() - s0;
  // Kontext: MC 1, Wind 5 m/s, Gelaende, Sicherheitshoehe 150 m, Sicherheitspolare; straight = ohne Umwege
  auto hx = [](double v) { char b[20]; std::snprintf(b, sizeof b, "%016llx", (unsigned long long)std::bit_cast<uint64_t>(v)); return std::string(b); };
  t = {"1", hx(1.0), hx(1.0), hx(0.0), hx(0.5), hx(1.5), hx(5.0), "1", "1", "0", hx(150.0), w == "straight" ? "1" : "2", "1"};
  ti = 0;
  Ctx x = read_ctx();
  TerrainRoute &tr = zeroed_new<TerrainRoute>();
  tr.Reset();
  tr.SetTerrain(terr());
  tr.UpdatePolar(x.gs, x.cfg, x.polar, x.safety, x.wind, 0);
  for (unsigned r = 0; r < reps; ++r) {
    uint64_t s = 88172645463325252ULL; sink = 0;
    auto rnd = [&s]() { s = s * 6364136223846793005ULL + 1442695040888963407ULL; return (double)((s >> 20) % 1000000) / 1e6; };
    ReachFan fixed;
    if (arrive)
      fixed = tr.SolveReach(AGeoPoint(GeoPoint(Angle::Native(w0 + 0.5 * dx), Angle::Native(s0 + 0.5 * dy)), 3000), x.cfg, 0, true, false);
    auto t0 = std::chrono::steady_clock::now();
    for (uint64_t k = 0; k < nops; ++k) {
      const double fx = rnd(), fy = rnd(), fz = rnd();
      if (arrive) {
        const AGeoPoint d(GeoPoint(Angle::Native(w0 + (0.3 + 0.4 * fx) * dx), Angle::Native(s0 + (0.3 + 0.4 * fy) * dy)), (int)(fz * 1500));
        if (w == "arrivebase") { sink += (uint64_t)(int64_t)d.altitude; continue; }
        auto a = fixed.FindPositiveArrival(d, tr.GetReachPolar());
        sink = sink * 31 + (a ? (uint64_t)(int64_t)a->direct * 7 + (uint64_t)a->terrain_valid + (a->terrain_valid != ReachResult::Validity::INVALID ? (uint64_t)(int64_t)a->terrain : 0) : 1);
      } else {
        const AGeoPoint o(GeoPoint(Angle::Native(w0 + (0.25 + 0.5 * fx) * dx), Angle::Native(s0 + (0.25 + 0.5 * fy) * dy)), 2000 + (int)(fz * 1500));
        if (w == "solvegen") { sink += (uint64_t)(int64_t)o.altitude; continue; }
        const ReachFan fan = tr.SolveReach(o, x.cfg, 0, true, false);
        FanSum fs;
        fan.AcceptInRange(bb, fs);
        sink = sink * 31 + fs.v + (uint64_t)(int64_t)fan.GetTerrainBase();
      }
    }
    times.push_back(std::chrono::duration<double, std::nano>(std::chrono::steady_clock::now() - t0).count() / (double)(nops ? nops : 1));
  }
  std::sort(times.begin(), times.end());
  std::printf("BENCH %s %lld %llu\n", w.c_str(), (long long)times[times.size() / 2], (unsigned long long)sink);
}

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream is(line);
    std::string c;
    if (!(is >> c)) continue;
    t.clear(); ti = 0;
    for (std::string v; is >> v;) t.push_back(v);
    if (c == "bench") { bench(); continue; }
    if (c == "finish") continue;
    std::printf("%s ", c.c_str());
    if (c == "tmap") {
      unsigned v[6]; for (auto &q : v) q = (unsigned)I();
      double b0 = N(), b1 = N(), b2 = N(), b3 = N();
      build_map(v[0], v[1], v[2], v[3], v[4], v[5], b0, b1, b2, b3);
      std::printf("ok");
    } else if (c == "reach") {
      Ctx x = read_ctx();
      int hmin = I();
      GeoPoint o = GP(); int oalt = I(); int hceil = I(); int do_solve_raw = I(); bool do_solve = do_solve_raw != 0; bool working = I() != 0;
      int nd = I();
      TerrainRoute &tr = zeroed_new<TerrainRoute>();
      tr.Reset();
      tr.SetTerrain(terr());
      tr.UpdatePolar(x.gs, x.cfg, x.polar, x.safety, x.wind, hmin);
      ReachFan fan = do_solve_raw == 2 ? ReachFan() : tr.SolveReach(AGeoPoint(o, oalt), x.cfg, hceil, do_solve, working);
      B(fan.IsEmpty()); SP(); PI(fan.GetTerrainBase()); SP(); D(fan.GetProjection().GetApproximateScale()); SP();
      for (int i = 0; i < nd; ++i) {
        GeoPoint dp = GP(); int da = I();
        auto r = fan.FindPositiveArrival(AGeoPoint(dp, da), tr.GetReachPolar());
        B((bool)r);
        if (r) { SP(); PI(r->direct); SP(); PI((int)r->terrain_valid); if (r->terrain_valid != ReachResult::Validity::INVALID) { SP(); PI(r->terrain); } }
        SP();
      }
      double b1 = N(), b2 = N(), b3 = N(), b4 = N();
      GeoBounds bb(GeoPoint(Angle::Native(std::min(b1, b2)), Angle::Native(std::max(b3, b4))),
                   GeoPoint(Angle::Native(std::max(b1, b2)), Angle::Native(std::min(b3, b4))));
      FanPrinter fp;
      fan.AcceptInRange(bb, fp);
    }
    std::printf("\n");
  }
  return 0;
}
