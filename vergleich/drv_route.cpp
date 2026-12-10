// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// drv_route.cpp: Treiber fuer das ORIGINAL-C++ (Engine/Route/*), Gegenstueck zu engine_route/src/bin/drv_route.rs.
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
      if ((mask >> idx) & 1) {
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

static void OL(const RouteLink &l) {
  OR(l.first); SP(); OR(l.second); SP(); D(l.d); SP(); D(l.inv_d); SP(); PI(l.polar_index);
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

struct FanPrinter : FlatTriangleFanVisitor {
  void VisitFan(FlatGeoPoint origin, std::span<const FlatGeoPoint> fan) noexcept override {
    std::printf("fan %d %d %zu", origin.x, origin.y, fan.size());
    for (auto &p : fan) std::printf(" %d %d", p.x, p.y);
    std::printf(" ");
  }
};

static void OSOL(const Route &r) {
  PI((long)r.size());
  for (auto &p : r) { SP(); OG(p); SP(); D(p.altitude); }
}


// covd: RoutePolar-Punkte mit gueltig=false behalten im Original ihren alten (unbelegten) Inhalt; Treiber legt Nullen fest
static void zero_polars(RoutePolars &r) { static_assert(sizeof(RoutePolar) * 2 <= sizeof(RoutePolars)); std::memset((void *)&r, 0, 2 * sizeof(RoutePolar)); }  // polar_glide, polar_cruise sind die ersten beiden Member
#include <new>
struct MiscHasher { constexpr std::size_t operator()(const RoutePoint &p) const noexcept { return p.x * std::size_t(104729) + p.y; } };  // wie RoutePlanner::RoutePointHasher
template <class T> static T &zeroed_new() { void *p = ::operator new(sizeof(T)); std::memset(p, 0, sizeof(T)); return *new (p) T; }  // Speicher vorher nullen (Treiberfestlegung, siehe oben)
static void zero_polar(RoutePolar &r) { std::memset((void *)&r, 0, sizeof(r)); }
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
    } else if (c == "rpolar") {
      GlideSettings gs; gs.SetDefaults(); gs.predict_wind_drift = I() != 0;
      double mc = N(), bugs = N(), ballast = N();
      GlidePolar p(0, bugs, ballast); p.SetMC(mc);
      double wb = N(), wn = N();
      bool glide = I() != 0;
      SpeedVector w(Angle::Native(wb), wn);
      RoutePolar rp; zero_polar(rp);
      rp.Initialise(gs, p, w, glide);
      for (unsigned i = 0; i < ROUTEPOLAR_POINTS; ++i) {
        auto &pt = rp.GetPoint(i);
        if (pt.valid) { D(pt.slowness); SP(); D(pt.gradient); SP(); D(pt.inv_gradient); SP(); } B(pt.valid); SP();
      }
      for (unsigned i = 0; i < ROUTEPOLAR_POINTS; ++i) {
        auto d = RoutePolar::IndexToDXDY(i);
        std::printf("%d %d ", d.x, d.y);
      }
    } else if (c == "rpolarx") {
      // covd2: wie rpolar, aber mit eigenen Polar-Koeffizienten (a b c)
      GlideSettings gs; gs.SetDefaults(); gs.predict_wind_drift = I() != 0;
      double mc = N(), bugs = N(), ballast = N();
      double pa = N(), pb = N(), pc = N();
      GlidePolar p(0, bugs, ballast); p.SetCoefficients(PolarCoefficients(pa, pb, pc), true); p.SetMC(mc);
      double wb = N(), wn = N();
      bool glide = I() != 0;
      SpeedVector w(Angle::Native(wb), wn);
      RoutePolar rp; zero_polar(rp);
      rp.Initialise(gs, p, w, glide);
      for (unsigned i = 0; i < ROUTEPOLAR_POINTS; ++i) {
        auto &pt = rp.GetPoint(i);
        if (pt.valid) { D(pt.slowness); SP(); D(pt.gradient); SP(); D(pt.inv_gradient); SP(); } B(pt.valid); SP();
      }
    } else if (c == "rpolars") {
      Ctx x = read_ctx();
      int hmin = I(), cruise = I(), ceiling = I();
      GeoPoint centre = GP();
      int nq = I();
      RoutePolars rp; zero_polars(rp);
      rp.SetConfig(x.cfg, cruise, ceiling);
      rp.Initialise(x.gs, x.polar, x.wind, hmin);
      FlatProjection proj(centre);
      B(rp.CanClimb()); SP(); PI(rp.GetFloor()); SP(); PI(rp.GetSafetyHeight()); SP(); PI(rp.cruise_altitude); SP(); PI(rp.climb_ceiling);
      SP(); B(rp.IsAirspaceEnabled()); SP(); B(rp.IsTerrainEnabled()); SP(); B(rp.IsTurningReachEnabled());
      for (int q = 0; q < nq; ++q) {
        int x1 = I(), y1 = I(), a1 = I(), x2 = I(), y2 = I(), a2 = I();
        RoutePoint p1(FlatGeoPoint(x1, y1), a1), p2(FlatGeoPoint(x2, y2), a2);
        RouteLink l(p1, p2, proj);
        std::printf(" | ");
        OL(l); SP();
        PI(rp.CalcTime(l)); SP(); D(rp.CalcVHeight(l)); SP();
        B(rp.IsAchievable(l, false)); SP(); B(rp.IsAchievable(l, true)); SP();
        PI(RoutePolars::RoundTime(rp.CalcTime(l))); SP();
        OL(rp.GenerateIntermediate(p1, p2, proj)); SP();
        OL(rp.NeighbourLink(p1, p2, proj, 1)); SP();
        OL(rp.NeighbourLink(p1, p2, proj, -1)); SP();
        PI(rp.CalcGlideArrival(AFlatGeoPoint(FlatGeoPoint(x1, y1), a1), FlatGeoPoint(x2, y2), proj)); SP();
        if (tmap) {
          auto cc = rp.CheckClearance(l, *tmap, proj);
          B((bool)cc); SP();
          if (cc) { OR(*cc); SP(); }
          GeoPoint og = proj.Unproject(FlatGeoPoint(x1, y1)), dg = proj.Unproject(FlatGeoPoint(x2, y2));
          OGV(rp.Intersection(AGeoPoint(og, a1), AGeoPoint(dg, a2), tmap.get(), proj)); SP();
          int idx = (q * 7 + x1) & 31;
          auto ri = rp.ReachIntercept(idx, AFlatGeoPoint(FlatGeoPoint(x1, y1), a1), og, tmap.get(), proj);
          PI(ri.x); SP(); PI(ri.y); SP();
        }
      }
    } else if (c == "rpolars2") {
      // covd2: RoutePolars zweimal initialisieren (Windwechsel, wie UpdatePolar im Betrieb): alter Punkt bleibt, valid wird falsch
      Ctx x = read_ctx();
      double wb2 = N(), wn2 = N();
      int hmin = I();
      GeoPoint centre = GP();
      int nq = I();
      RoutePolars rp; zero_polars(rp);
      rp.SetConfig(x.cfg, 0, 0);
      rp.Initialise(x.gs, x.polar, x.wind, hmin);
      rp.Initialise(x.gs, x.polar, SpeedVector(Angle::Native(wb2), wn2), hmin);
      FlatProjection proj(centre);
      for (int q = 0; q < nq; ++q) {
        int x1 = I(), y1 = I(), a1 = I(), x2 = I(), y2 = I(), a2 = I();
        RoutePoint p1(FlatGeoPoint(x1, y1), a1), p2(FlatGeoPoint(x2, y2), a2);
        RouteLink l(p1, p2, proj);
        std::printf(" | ");
        OL(l); SP();
        PI(rp.CalcTime(l)); SP(); B(rp.IsAchievable(l, false)); SP(); B(rp.IsAchievable(l, true)); SP();
      }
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
    } else if (c == "areach") {
      // covd2: AirspaceRoute::SolveReach (geerbt von TerrainRoute), nur Kopfwerte + Faecher
      Ctx x = read_ctx();
      int hmin = I();
      GeoPoint o = GP(); int oalt = I(); int hceil = I(); int do_solve_raw = I(); bool do_solve = do_solve_raw != 0; bool working = I() != 0;
      AirspaceRoute &ar = zeroed_new<AirspaceRoute>();
      ar.SetTerrain(terr());
      ar.UpdatePolar(x.gs, x.cfg, x.polar, x.safety, x.wind, hmin);
      ReachFan fan = ar.SolveReach(AGeoPoint(o, oalt), x.cfg, hceil, do_solve, working);
      B(fan.IsEmpty()); SP(); PI(fan.GetTerrainBase()); SP(); D(fan.GetProjection().GetApproximateScale()); SP();
      double b1 = N(), b2 = N(), b3 = N(), b4 = N();
      GeoBounds bb(GeoPoint(Angle::Native(std::min(b1, b2)), Angle::Native(std::max(b3, b4))),
                   GeoPoint(Angle::Native(std::max(b1, b2)), Angle::Native(std::min(b3, b4))));
      FanPrinter fp;
      fan.AcceptInRange(bb, fp);
      ar.~AirspaceRoute();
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
        OGV(tr.Intersection(ao, ad));
        if (rep > 0) {
          if (rep == 3) tr.RoutePlanner::UpdatePolar(x.gs, x.cfg, x.polar, x.wind);
          AGeoPoint ad2(d, rep == 2 ? dalt + 37 : dalt);
          SP(); B(tr.Solve(ao, ad2, x.cfg, hceil)); SP(); OSOL(tr.GetSolution());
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
        OGV(ar.Intersection(ao, ad));
        if (rep > 0) {
          if (rep == 3) ar.RoutePlanner::UpdatePolar(x.gs, x.cfg, x.polar, x.wind);
          AGeoPoint ad2(d, rep == 2 ? dalt + 37 : dalt);
          SP(); B(ar.Solve(ao, ad2, x.cfg, hceil)); SP(); OSOL(ar.GetSolution());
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
        OGV(tr.Intersection(ao2, ad2));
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
        OGV(ar.Intersection(ao2, ad2));
        ar.~AirspaceRoute();
      }
    } else if (c == "rres") {
      ReachResult r;
      r.direct = I(); r.terrain = I(); r.terrain_valid = (ReachResult::Validity)I();
      int dl = I();
      B(r.IsReachableDirect()); SP(); B(r.IsReachableTerrain()); SP(); B(r.IsReachRelevant()); SP();
      // Division durch direct == 0 ist im Original undefiniert: nicht aufrufen
      if (r.terrain_valid != ReachResult::Validity::VALID || std::abs(r.direct - r.terrain) < 10 || r.direct != 0) B(r.IsDeltaConsiderable());
      else std::printf("x");
      SP();
      ReachResult r2 = r; r2.Add(dl); PI(r2.direct); SP(); PI(r2.terrain); SP();
      r2 = r; r2.Subtract(dl); PI(r2.direct); SP(); PI(r2.terrain); SP();
      r2 = r; r2.Clear(); PI((int)r2.terrain_valid);
    } else if (c == "tnear") {
      // w30: DIREKTER Aufruf von TerrainRoute::AddNearbyTerrain mit vorgegebener Projektion (siehe drv_route.rs)
      Ctx x = read_ctx();
      x.cfg.allow_climb = false;  // siehe drv_route.rs: e1->p nicht erreichbar, kein LinkCleared ohne A*-Knoten
      GeoPoint centre = GP();
      double pcos = N(), prcos = N(), pscale = N();
      int v[12];
      for (int &e : v) e = I();
      auto pt = [&v](int k) { return RoutePoint(FlatGeoPoint(v[3 * k], v[3 * k + 1]), v[3 * k + 2]); };
      const RoutePoint e1 = pt(0), e2 = pt(1), p = pt(2), goal = pt(3);
      TerrainRoute &tr = zeroed_new<TerrainRoute>();
      tr.Reset();
      tr.UpdatePolar(x.gs, x.cfg, x.polar, x.safety, x.wind, 0);
      tr.rpolars_route.SetConfig(x.cfg, 100000000, 100000000);
      // FlatProjection ist eine class mit implizit privaten Feldern: gleicher Aufbau (FlatProjection.hpp:24-37) per memcpy
      struct ProjFelder { GeoPoint center; double cos, r_cos, approx_scale; } pf{centre, pcos, prcos, pscale};
      static_assert(sizeof(ProjFelder) == sizeof(FlatProjection));
      std::memcpy((void *)&tr.projection, &pf, sizeof(pf));
      tr.astar_goal = goal;
      const RouteLink e(e1, e2, tr.projection);
      tr.AddNearbyTerrain(p, e);
      const RouteLink cl(e1, p, tr.projection);
      B(cl.IsShort()); SP(); B(cl.d > 0); SP(); B(tr.IsSetUnique(cl));
      for (int sign : {1, -1}) {
        const RouteLink ld = tr.rpolars_route.NeighbourLink(e1, p, tr.projection, sign);
        SP(); OR(ld.second); SP(); B(tr.IsSetUnique(ld));
      }
    } else if (c == "rmisc") {
      // covd: StaticRoute, RouteLink::Distance, AStar(node)/GetNodeCount, RasterMap::GetBounds
      int n = I();
      Route src;
      for (int i = 0; i < n; ++i) { GeoPoint g = GP(); int al = I(); src.push_back(AGeoPoint(g, al)); }
      StaticRoute sr; sr.clear();
      sr = src;
      PI(sr.size()); SP(); B(sr.full()); SP(); B(sr.empty());
      for (auto &q : sr) { SP(); OG(q); SP(); PI(q.altitude); }
      SP();
      int x1 = I(), y1 = I(), a1 = I(), x2 = I(), y2 = I(), a2 = I();
      RouteLink l(RoutePoint(FlatGeoPoint(x1, y1), a1), RoutePoint(FlatGeoPoint(x2, y2), a2), FlatProjection(GeoPoint(Angle::Degrees(8), Angle::Degrees(47))));
      PI(l.Distance()); SP();
      AStar<RoutePoint, MiscHasher> as(RoutePoint(FlatGeoPoint(x1, y1), a1));
      PI(as.GetNodeCount()); SP();
      as.Restart(RoutePoint(FlatGeoPoint(x2, y2), a2));
      PI(as.GetNodeCount()); SP();
      { AStar<RoutePoint, MiscHasher> ad; PI(ad.GetNodeCount()); SP(); FlatTriangleFan ft; PI(ft.GetVertices().size()); SP();
        ReachResult rr0; rr0.Clear(); PI((int)rr0.terrain_valid); SP(); AirspaceRoute ar0; PI(ar0.AirspaceSize()); SP(); }
      if (!tmap) std::printf("none");
      else { const GeoBounds &gb = tmap->GetBounds(); D(gb.GetWest().Native()); SP(); D(gb.GetEast().Native()); SP(); D(gb.GetNorth().Native()); SP(); D(gb.GetSouth().Native()); }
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
