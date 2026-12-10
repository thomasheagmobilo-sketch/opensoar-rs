// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright The XCSoar Project (eingebundene Originalquellen)
// Treiber w27_route: ORIGINAL Task/ProtectedRoutePlanner.cpp, Task/RoutePlannerGlue.cpp und Airspace/ActivePredicate.cpp
// direkt eingebunden. Einfädig; die Sperren selbst werden nicht verglichen. Spiegel: computer/src/bin/drv_w27_route.rs.
// "neu terrain tmode nas {Luftraum}* qnh act warn bits polar" legt einen Fall an, danach je Zeile eine Operation.
// Solve/Intersection ruft das Original nur mit Gelände auf (Lease auf nullptr wäre undefiniert): sonst ausgelassen.
#include "w27_common.hpp"
#include "Engine/Airspace/AirspaceCircle.hpp"
#include "Engine/Airspace/AirspacePolygon.hpp"
#include "Engine/Airspace/AirspaceWarningManager.hpp"
#include "Engine/Airspace/AirspaceWarningConfig.hpp"
#include "Atmosphere/Pressure.hpp"
#include "Engine/Route/FlatTriangleFanVisitor.hpp"
#include "Task/ProtectedRoutePlanner.cpp"
#include "Task/RoutePlannerGlue.cpp"
#include "Airspace/ProtectedAirspaceWarningManager.cpp"
#include "Airspace/ActivePredicate.cpp"

struct Fall {
  Airspaces airspaces;
  std::vector<AirspacePtr> pool;
  AirspaceWarningConfig cfg{};
  std::unique_ptr<AirspaceWarningManager> mgr;
  std::unique_ptr<ProtectedAirspaceWarningManager> pm;
  RasterTerrain *terr = nullptr;
  RoutePlannerGlue *glue = nullptr;
  std::unique_ptr<ProtectedRoutePlanner> prp;
  GlideSettings glide;
  RoutePlannerConfig route;
  bool terrain_an = false;
};

static AirspaceAltitude lies_hoehe(Tok &in) {
  AirspaceAltitude a;
  a.reference = (AltitudeReference)in.u();
  a.altitude = in.n();
  a.flight_level = in.n();
  a.altitude_above_terrain = in.n();
  return a;
}

static AirspaceActivity aktiv(int code) {
  AirspaceActivity a;
  if (code == 100) a.SetWeekdays();
  else if (code == 101) a.SetWeekend();
  else a = AirspaceActivity((int8_t)code);
  return a;
}

static void klassen(Fall &f, const std::string &bits) {
  for (unsigned k = 0; k < AIRSPACECLASSCOUNT; ++k) f.cfg.class_warnings[k] = bits[k] == '1';
}

static void polar(Fall &f, Tok &in) {
  const double mc = in.n(), wb = in.n(), ws = in.n();
  f.route.SetDefaults();
  f.route.mode = (RoutePlannerConfig::Mode)in.u();
  f.route.reach_calc_mode = (RoutePlannerConfig::ReachMode)in.u();
  f.route.allow_climb = in.u() != 0;
  f.route.use_ceiling = in.u() != 0;
  f.route.safety_height_terrain = in.n();
  const int hmin = in.i();
  const GlidePolar gp(mc);
  const SpeedVector wind(Angle::Degrees(wb), ws);
  f.prp->SetPolars(f.glide, f.route, gp, gp, wind, hmin);
}

static AGeoPoint ageo(Tok &in) {
  const GeoPoint g = in.geo();
  const double alt = in.n();
  return AGeoPoint(g, alt);
}

class Faecher final : public FlatTriangleFanVisitor {
public:
  OtOut &o;
  explicit Faecher(OtOut &_o) : o(_o) {}
  void VisitFan(FlatGeoPoint origin, std::span<const FlatGeoPoint> fan) noexcept override {
    o.u((unsigned)origin.x); o.u((unsigned)origin.y); o.u((unsigned)fan.size());
    for (const auto &p : fan) { o.u((unsigned)p.x); o.u((unsigned)p.y); }
  }
};

int main() {
  std::unique_ptr<Fall> f;
  std::string line;
  while (std::getline(std::cin, line)) {
    Tok in(line);
    const std::string op = in.s();
    if (op.empty()) continue;
    OtOut o;
    if (op == "neu") {
      if (f) f->prp.reset();
      f = std::make_unique<Fall>();
      const bool terrain = in.u() != 0;
      const unsigned tmode = in.u();
      const unsigned nas = in.u();
      for (unsigned k = 0; k < nas; ++k) {
        const unsigned kind = in.u();
        AirspacePtr p;
        if (kind == 0) {
          const GeoPoint loc = in.geo();
          const double r = in.n();
          p = std::make_shared<AirspaceCircle>(loc, r);
        } else {
          const unsigned convex = in.u(), n = in.u();
          std::vector<GeoPoint> pts;
          for (unsigned q = 0; q < n; ++q) pts.push_back(in.geo());
          auto pg = std::make_shared<AirspacePolygon>(pts);
          if (convex) pg->MakeConvex();
          p = pg;
        }
        const unsigned cls = in.u(), typ = in.u();
        const AirspaceAltitude base = lies_hoehe(in);
        const AirspaceAltitude top = lies_hoehe(in);
        const int days = in.i();
        p->SetProperties("L" + std::to_string(k), (AirspaceClass)cls, (AirspaceClass)typ, base, top);
        p->SetDays(aktiv(days));
        f->pool.push_back(p);
        f->airspaces.Add(p);
      }
      f->airspaces.Optimise();
      const double qnh = in.n();
      f->airspaces.SetFlightLevels(AtmosphericPressure::HectoPascal(qnh));
      f->airspaces.SetActivity(aktiv(in.i()));
      const bool warn = in.u() != 0;
      f->cfg.warning_time = std::chrono::duration<unsigned>(30);
      f->cfg.acknowledgement_time = std::chrono::duration<unsigned>(30);
      f->cfg.altitude_warning_margin = 100;
      klassen(*f, in.s());
      if (warn) {
        f->mgr = std::make_unique<AirspaceWarningManager>(f->cfg, f->airspaces);
        f->pm = std::make_unique<ProtectedAirspaceWarningManager>(*f->mgr);
      }
      f->glue = mk_args<RoutePlannerGlue>();
      f->prp = std::make_unique<ProtectedRoutePlanner>(*f->glue, f->airspaces, f->pm.get());
      f->glide.SetDefaults();
      if (terrain) {
        f->terr = mk_args<RasterTerrain>();
        build_map(f->terr->map, 128, 128, 32, 32, 0xffff, tmode, 9.0, 11.0, 49.0, 51.0);
        f->terrain_an = true;
        f->prp->SetTerrain(f->terr);
      }
      polar(*f, in);
    } else if (op == "route") {
      const AGeoPoint dest = ageo(in);
      const AGeoPoint start = ageo(in);
      const int ceil = in.i();
      if (f->terrain_an) {
        f->prp->SolveRoute(dest, start, f->route, ceil);
        const auto &sol = f->glue->GetSolution();
        o.u((unsigned)sol.size());
        for (const auto &p : sol) { o.gp(p); o.d(p.altitude); }
      }
    } else if (op == "reach") {
      const AGeoPoint origin = ageo(in);
      const int ceil = in.i();
      const bool solve = in.u() != 0;
      f->prp->SolveReach(origin, f->route, ceil, solve);
    } else if (op == "find") {
      const auto r = f->prp->FindPositiveArrival(ageo(in));
      o.b(r.has_value());
      if (r) { o.u((unsigned)r->direct); o.u((unsigned)r->terrain); o.u((unsigned)r->terrain_valid); }
    } else if (op == "accept") {
      const GeoPoint nw = in.geo(), se = in.geo();
      const bool working = in.u() != 0;
      Faecher v(o);
      f->prp->AcceptInRange(GeoBounds(nw, se), v, working);
    } else if (op == "ack") {
      const unsigned k = in.u();
      const bool set = in.u() != 0;
      if (f->mgr && k < f->pool.size()) f->mgr->AcknowledgeDay(f->pool[k], set);
    } else if (op == "cfg") {
      klassen(*f, in.s());
      if (f->mgr) f->mgr->SetConfig(f->cfg);
    } else if (op == "polar") {
      polar(*f, in);
    } else if (op == "base") {
      o.u((unsigned)f->prp->GetTerrainBase());
    } else if (op == "proj") {
      const GeoPoint g = in.geo();
      if (!f->prp->IsTerrainReachEmpty()) {
        const FlatGeoPoint p = f->prp->GetTerrainReachProjection().ProjectInteger(g);
        o.u((unsigned)p.x); o.u((unsigned)p.y);
      }
    } else if (op == "inter") {
      const AGeoPoint a = ageo(in);
      const AGeoPoint b = ageo(in);
      if (f->terrain_an) o.gp(f->glue->Intersection(a, b));
    } else if (op == "reset") {
      f->prp->Reset();
    } else if (op == "clearreach") {
      f->prp->ClearReach();
    } else if (op == "terrain") {
      const bool an = in.u() != 0;
      f->terrain_an = an && f->terr;
      f->prp->SetTerrain(f->terrain_an ? f->terr : nullptr);
    }
    o.b(f->prp->IsTerrainReachEmpty());
    o.u((unsigned)f->prp->GetTerrainBase());
    o.u((unsigned)f->glue->planner.AirspaceSize());
    for (const auto &p : f->pool)
      o.b(ActiveAirspacePredicate(f->pm.get())(*p));
    std::printf("%s %s\n", op.c_str(), o.s.c_str());
    std::fflush(stdout);
  }
}
