// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// drv_wege.cpp: Treiber fuer das ORIGINAL-C++ der Wegsuche (Engine/Route/*), Gegenstueck zu computer/src/bin/drv_wege.rs (Gelaende dort: terrain_core).
// Gelaende: ECHTE RasterMap/RasterTileCache, synthetisch befuellt ueber den oeffentlichen Ladeweg
// (SetSize, SetLatLonBounds, PutOverviewTile, PutTileData, FinishTileUpdate, UpdateProjection) wie Terrain/Loader.cpp.
// Eingabe/Ausgabe: je Zeile ein Befehl, Gleitkommazahlen als 16-stellige Hex-Strings der Bits.
#include <algorithm>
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
#include <boost/geometry/geometry.hpp>
#include <boost/geometry/index/rtree.hpp>
#include <boost/geometry/index/predicates.hpp>
#define private public
#define protected public
#include "Engine/Airspace/Airspaces.hpp"
#include "Engine/Airspace/AbstractAirspace.hpp"
#include "Engine/Airspace/AirspaceCircle.hpp"
#include "Engine/Airspace/AirspacePolygon.hpp"
#include "Engine/Airspace/Predicate/AirspacePredicate.hpp"
#include "Engine/GlideSolvers/GlidePolar.hpp"
#include "Engine/GlideSolvers/GlideSettings.hpp"
#include "Engine/Route/AirspaceRoute.hpp"
#include "Engine/Route/TerrainRoute.hpp"
#include "Engine/Route/RoutePolar.hpp"
#include "Engine/Route/RoutePolars.hpp"
#include "Engine/Route/RouteLink.hpp"
#include "Engine/Route/ReachFan.hpp"
#include "Engine/Route/ReachResult.hpp"
#include "Engine/Route/FlatTriangleFanVisitor.hpp"
#include "Geo/GeoPoint.hpp"
#include "Geo/SpeedVector.hpp"
#include "Geo/Flat/FlatProjection.hpp"
#include "Math/Angle.hpp"
#include "Terrain/RasterMap.hpp"
#include "Terrain/jasper/jas_seq.h"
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
static void OGV(const GeoPoint &p) {
  B(p.IsValid());
  if (p.IsValid()) {
    SP();
    OG(p);
  }
}
static void OR(const RoutePoint &p) {
  PI(p.x); SP(); PI(p.y); SP(); PI(p.altitude);
}

// ---------------- Gelaende: echte RasterMap mit synthetisch gefuellten Kacheln ----------------
static int64_t md(int64_t a, int64_t m) { return ((a % m) + m) % m; }
static int64_t tri(int64_t a, int64_t p) { return md(a, 2 * p) - p; }
static int16_t synth_height(int64_t x, int64_t y, unsigned mode) {
  if ((mode & 1) && md((x / 6) * 7 + (y / 6) * 3, 53) == 0) return -32768;
  if ((mode & 2) && md((x / 5) + (y / 9) * 2, 31) == 0) return -30500;
  if (mode & (1u << 19)) {   // wege1: um (64,64) spiegelgleiche Formen, ergibt gleich teure Umwege links/rechts
    int64_t ax = std::llabs(x - 64), ay = std::llabs(y - 64);
    int64_t w = (mode >> 3) & 15, l = 4 * ((mode >> 7) & 31), hh = 500 * (1 + ((mode >> 12) & 7));
    switch ((mode >> 20) & 3) {
    case 1: return (int16_t)(ax <= w && ay <= l ? hh : 200);
    case 2: return (int16_t)(ax <= w && ay > 3 && ay <= l ? hh : 200);
    case 3: return (int16_t)(md(x, 16) < w && md(y, 16) < w && ax <= l && ay <= l ? hh : 200);
    default: return 300;
    }
  }
  if (mode & 4) {   // covf: radiale Kaemme um (64,64), Bit 3-6 Sektorbreite, Bit 7-10 Kammhoehe, Bit 11-12 Terrassenstufe, Bit 13 + 14-18 Randwall (reine Ganzzahlrechnung, identisch in terrain.rs)
    int64_t dx = x - 64, dy = y - 64;
    int64_t m = std::llabs(dx) + std::llabs(dy) + 1;
    int64_t q = dx >= 0 ? 64 + (dy * 64) / m : 192 - (dy * 64) / m;
    int64_t sec = 1 + ((mode >> 3) & 15);
    int64_t ridge = ((q / sec) % 2 == 0) ? 0 : 200 * (1 + ((mode >> 7) & 15));
    static const int64_t step[4] = {30, 10, 60, 0};
    int64_t terr = (m / 8) * step[(mode >> 11) & 3];
    if ((mode & 8192) && m > 6 + 2 * (int64_t)((mode >> 14) & 31)) terr += 3500;
    return (int16_t)std::min<int64_t>(100 + ridge + terr, 30000);
  }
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

// ---------------- Luftraeume ----------------
static std::unique_ptr<Airspaces> master;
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
static void acommon(const AirspacePtr &p) {
  std::string name = S();
  int cls = I();
  int typ = I();
  AirspaceAltitude b = ALT();
  AirspaceAltitude tp = ALT();
  int days = I();
  p->SetProperties(std::move(name), (AirspaceClass)cls, (AirspaceClass)typ, b, tp);
  p->SetDays(ACT(days));
  master->Add(p);
}

static void OSOL(const Route &r) {
  PI((long)r.size());
  for (auto &p : r) { SP(); OG(p); SP(); D(p.altitude); }
}


#include <new>
template <class T> static T &zeroed_new() { void *p = ::operator new(sizeof(T)); std::memset(p, 0, sizeof(T)); return *new (p) T; }  // Speicher vorher nullen (Treiberfestlegung, siehe oben)
// Kosten und Gitterpunkte je Teilstrecke der Loesung (A* selbst ist nach Solve geleert)
static void OKOST(const RoutePlanner &r) {
  PI(r.h_min); SP(); PI(r.h_max);
  const Route &sol = r.GetSolution();
  for (size_t i = 0; i + 1 < sol.size(); ++i) {
    const RoutePoint a(r.projection.ProjectInteger(sol[i]), (int)sol[i].altitude);
    const RoutePoint b(r.projection.ProjectInteger(sol[i + 1]), (int)sol[i + 1].altitude);
    const RouteLink l(a, b, r.projection);
    SP(); OR(a); SP(); OR(b); SP(); PI(l.polar_index); SP(); PI(r.rpolars_route.CalcTime(l)); SP(); D(r.rpolars_route.CalcVHeight(l));
  }
}

// bench <art> <wiederholungen> <nops>: routegen/route je Wegsuche, figen/fi je Sichtschnitt
static void bench() {
  std::string w = S();
  int reps = std::max(1, I());
  uint64_t nops = std::stoull(S());
  const GeoBounds &bb = tmap->GetBounds();
  const double w0 = bb.GetWest().Native(), s0 = bb.GetSouth().Native();
  const double dx = bb.GetEast().Native() - w0, dy = bb.GetNorth().Native() - s0;
  Ctx x;
  x.gs.SetDefaults();
  x.polar.SetMC(1);
  x.safety.SetMC(0.5);
  x.wind = SpeedVector(Angle::Native(1.5), 5);
  x.cfg.SetDefaults();
  x.cfg.mode = (RoutePlannerConfig::Mode)1;
  x.cfg.safety_height_terrain = 150;
  TerrainRoute &tr = zeroed_new<TerrainRoute>();
  tr.Reset();
  tr.SetTerrain(terr());
  tr.UpdatePolar(x.gs, x.cfg, x.polar, x.safety, x.wind, 0);
  auto geo = [&](double fx, double fy) { return GeoPoint(Angle::Native(w0 + fx * dx), Angle::Native(s0 + fy * dy)); };
  std::vector<double> times;
  uint64_t sink = 0;
  for (int rep = 0; rep < reps; ++rep) {
    uint64_t s = 88172645463325252ull;
    sink = 0;
    auto rnd = [&]() { s = s * 6364136223846793005ull + 1442695040888963407ull; return (double)((s >> 20) % 1000000) / 1e6; };
    auto t0 = std::chrono::steady_clock::now();
    for (uint64_t n = 0; n < nops; ++n) {
      const double a = rnd(), b = rnd(), c = rnd(), d = rnd(), e = rnd();
      const GeoPoint o = geo(0.30 + 0.1 * a, 0.35 + 0.3 * b), z = geo(0.55 + 0.1 * c, 0.35 + 0.3 * d);
      const int ho = 1500 + (int)(e * 1500), hz = 600 + (int)(e * 700);
      if (w == "routegen" || w == "figen") {
        sink += (uint64_t)ho + (uint64_t)hz;
      } else if (w == "fi") {
        auto r = tmap->FirstIntersection(o, ho, z, hz, ho - hz, 5000, 150);
        sink = sink * 31 + (r ? (uint64_t)(int64_t)r.height : 1u);
      } else {
        sink = sink * 31 + tr.Solve(AGeoPoint(o, ho), AGeoPoint(z, hz), x.cfg, 5000);
        for (auto &p : tr.GetSolution()) sink = sink * 31 + (uint64_t)(int64_t)p.altitude + (uint64_t)(int64_t)(p.longitude.Native() * 1e7);
      }
    }
    times.push_back(std::chrono::duration<double, std::nano>(std::chrono::steady_clock::now() - t0).count() / (double)std::max<uint64_t>(nops, 1));
  }
  std::sort(times.begin(), times.end());
  std::printf("BENCH %s %lld %llu", w.c_str(), (long long)times[times.size() / 2], (unsigned long long)sink);
}

int main() {
  master = std::make_unique<Airspaces>();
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
    if (c == "finish") continue;
    if (c == "bench") { bench(); std::printf("\n"); continue; }
    std::printf("%s ", c.c_str());

    if (c == "tmap") {
      if (t[1] == "none") {
        tmap.reset();
      } else {
        unsigned sx = I(), sy = I(), tsx = I(), tsy = I(), mask = I(), mode = I();
        double a1 = N(), a2 = N(), a3 = N(), a4 = N();
        build_map(sx, sy, tsx, tsy, mask, mode, a1, a2, a3, a4);
      }
      std::printf("ok");
    } else if (c == "th") {
      GeoPoint p = GP();
      if (!tmap) std::printf("none");
      else { auto h = tmap->GetHeight(p); PI(h.GetValue()); }
    } else if (c == "tfi") {
      GeoPoint o = GP(); int ho = I(); GeoPoint d = GP(); int hd = I(); int virt = I(), ceil_ = I(), safety = I();
      if (!tmap) std::printf("none");
      else {
        auto r = tmap->FirstIntersection(o, ho, d, hd, virt, ceil_, safety);
        B((bool)r);
        if (r) { SP(); OG(r.location); SP(); PI(r.height); }
      }
    } else if (c == "tgi") {
      GeoPoint o = GP(); int ho = I(), hg = I(); GeoPoint d = GP(); int fl = I();
      if (!tmap) std::printf("none");
      else OGV(tmap->GroundIntersection(o, ho, hg, d, fl));
    } else if (c == "troute" || c == "aroute") {
      Ctx x = read_ctx();
      int hmin = I();
      GeoPoint o = GP(); int oalt = I(); GeoPoint d = GP(); int dalt = I(); int hceil = I();
      int condmode = I();
      int rep = I();
      AGeoPoint ao(o, oalt), ad(d, dalt);
      if (c == "troute") {
        TerrainRoute &tr = zeroed_new<TerrainRoute>();
        tr.Reset();
        tr.SetTerrain(terr());
        tr.UpdatePolar(x.gs, x.cfg, x.polar, x.safety, x.wind, hmin);
        bool ok = tr.Solve(ao, ad, x.cfg, hceil);
        B(ok); SP(); OSOL(tr.GetSolution()); SP();
        OGV(tr.Intersection(ao, ad)); SP(); OKOST(tr);
        if (rep > 0) {
          if (rep == 3) tr.RoutePlanner::UpdatePolar(x.gs, x.cfg, x.polar, x.wind);
          AGeoPoint ad2(d, rep == 2 ? dalt + 37 : dalt);
          SP(); B(tr.Solve(ao, ad2, x.cfg, hceil)); SP(); OSOL(tr.GetSolution()); SP(); OKOST(tr);
        }
      } else {
        AirspaceRoute &ar = zeroed_new<AirspaceRoute>();
        ar.SetTerrain(terr());
        ar.UpdatePolar(x.gs, x.cfg, x.polar, x.safety, x.wind, hmin);
        AirspacePredicate cond = [condmode](const AbstractAirspace &a) {
          return condmode == 0 || (int)a.GetType() % condmode != 0;
        };
        ar.Synchronise(*master, cond, ao, ad);
        PI(ar.AirspaceSize()); SP();
        bool ok = ar.Solve(ao, ad, x.cfg, hceil);
        B(ok); SP(); OSOL(ar.GetSolution()); SP();
        OGV(ar.Intersection(ao, ad)); SP(); OKOST(ar);
        if (rep > 0) {
          if (rep == 3) ar.RoutePlanner::UpdatePolar(x.gs, x.cfg, x.polar, x.wind);
          AGeoPoint ad2(d, rep == 2 ? dalt + 37 : dalt);
          SP(); B(ar.Solve(ao, ad2, x.cfg, hceil)); SP(); OSOL(ar.GetSolution()); SP(); OKOST(ar);
        }
        ar.~AirspaceRoute();  // wie im Original: loescht die Clearances der geteilten Luftraeume (Rust: Drop)
      }
    } else if (c == "troute2" || c == "aroute2") {
      // mut5: Planer wiederverwenden wie im Betrieb (ProtectedRoutePlanner: SolveRoute = Synchronise + Solve, ResetFlight = Reset).
      // Solve A auf demselben Planer, dann modus 0: Reset(); modus 1: kein Reset; danach Synchronise (nur Luftraum) + Solve B. Ausgabe: nur B.
      Ctx x = read_ctx();
      int hmin = I();
      GeoPoint o = GP(); int oalt = I(); GeoPoint d = GP(); int dalt = I(); int hceil = I();
      int condmode = I();
      int modus = I();
      GeoPoint o2 = GP(); int oalt2 = I(); GeoPoint d2 = GP(); int dalt2 = I(); int hceil2 = I();
      AGeoPoint ao(o, oalt), ad(d, dalt), ao2(o2, oalt2), ad2(d2, dalt2);
      if (c == "troute2") {
        TerrainRoute &tr = zeroed_new<TerrainRoute>();
        tr.Reset();
        tr.SetTerrain(terr());
        tr.UpdatePolar(x.gs, x.cfg, x.polar, x.safety, x.wind, hmin);
        tr.Solve(ao, ad, x.cfg, hceil);
        if (modus == 0) tr.Reset();
        bool ok = tr.Solve(ao2, ad2, x.cfg, hceil2);
        B(ok); SP(); OSOL(tr.GetSolution()); SP();
        OGV(tr.Intersection(ao2, ad2)); SP(); OKOST(tr);
      } else {
        AirspaceRoute &ar = zeroed_new<AirspaceRoute>();
        ar.SetTerrain(terr());
        ar.UpdatePolar(x.gs, x.cfg, x.polar, x.safety, x.wind, hmin);
        AirspacePredicate cond = [condmode](const AbstractAirspace &a) {
          return condmode == 0 || (int)a.GetType() % condmode != 0;
        };
        ar.Synchronise(*master, cond, ao, ad);
        ar.Solve(ao, ad, x.cfg, hceil);
        if (modus == 0) ar.Reset();
        ar.Synchronise(*master, cond, ao2, ad2);
        PI(ar.AirspaceSize()); SP();
        bool ok = ar.Solve(ao2, ad2, x.cfg, hceil2);
        B(ok); SP(); OSOL(ar.GetSolution()); SP();
        OGV(ar.Intersection(ao2, ad2)); SP(); OKOST(ar);
        ar.~AirspaceRoute();
      }
    } else if (c == "areset") {
      master = std::make_unique<Airspaces>();
      std::printf("ok");
    } else if (c == "acircle") {
      GeoPoint loc = GP();
      double r = N();
      acommon(std::make_shared<AirspaceCircle>(loc, r));
      std::printf("ok");
    } else if (c == "apoly") {
      int n = I();
      std::vector<GeoPoint> pts;
      for (int k = 0; k < n; ++k) pts.push_back(GP());
      auto p = std::make_shared<AirspacePolygon>(pts);
      acommon(p);
      std::printf("ok");
    } else if (c == "aopt") {
      master->Optimise();
      std::printf("size %u", master->GetSize());
    } else {
      std::printf("UNBEKANNT");
    }
    std::printf("\n");
  }
  return 0;
}
