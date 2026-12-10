// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright The XCSoar Project (eingebundene Originalquellen)
// Treiber w27_ptm: ORIGINAL Task/ProtectedTaskManager.cpp (+ ProtectedRoutePlanner.cpp, RoutePlannerGlue.cpp) direkt eingebunden.
// Eingabe: "neu ..." legt einen Fall an, jede weitere Zeile ist eine Operation; je Zeile eine Ausgabezeile mit Rückgabewert
// und Zustand. Einfädig; die Sperren selbst (Guard/Mutex) werden nicht verglichen. Spiegel: computer/src/bin/drv_w27_ptm.rs.
#include <cstdlib>
#include <new>
/* Heap genullt: Felder, die das Original nie initialisiert (z.B. TaskStats::distance_max_total vor dem
   ersten Voll-Update), haben damit einen festen Wert statt Zufall und werden ungefiltert verglichen. */
void *operator new(std::size_t n) { if (void *p = std::calloc(1, n ? n : 1)) return p; throw std::bad_alloc(); }
void operator delete(void *p) noexcept { std::free(p); }
void operator delete(void *p, std::size_t) noexcept { std::free(p); }

#include "w27_common.hpp"
#include "Task/ProtectedTaskManager.cpp"
#include "Task/ProtectedRoutePlanner.cpp"
#include "Task/RoutePlannerGlue.cpp"
#include "Airspace/ProtectedAirspaceWarningManager.cpp"
#include "Airspace/ActivePredicate.cpp"
#include "Engine/Task/Stats/StartStats.cpp"
#include "Engine/GlideSolvers/GlueGlideState.cpp"
#include "Task/ProtectedTaskManager.hpp"
#include "Task/ProtectedRoutePlanner.hpp"
#include "Task/RoutePlannerGlue.hpp"

struct Fall {
  TaskBehaviour tb;
  Waypoints wps;
  RasterTerrain *terr = nullptr;
  Airspaces airspaces;
  EvLog ev;
  TaskManager *tm = nullptr;
  RoutePlannerGlue glue;
  std::unique_ptr<ProtectedRoutePlanner> prp;
  std::unique_ptr<ProtectedTaskManager> ptm;
  AircraftState last;
  unsigned nwp = 0;
};

static std::unique_ptr<OrderedTask> bau_aufgabe(Fall &f, unsigned fac, unsigned ntp, unsigned first,
                                                const OrderedTaskSettings &ots) {
  auto task = std::make_unique<OrderedTask>(f.tb);
  task->SetFactory(factory_type(fac));
  task->SetOrderedTaskSettings(ots);
  auto &factory = task->GetFactory();
  for (unsigned i = 0; i < ntp; ++i) {
    auto wp = f.wps.LookupId((first + i - 1) % f.nwp + 1);
    if (!wp) continue;
    std::unique_ptr<OrderedTaskPoint> tp;
    if (i == 0) tp = factory.CreateStart(std::move(wp));
    else if (i + 1 == ntp) tp = factory.CreateFinish(std::move(wp));
    else tp = factory.CreateIntermediate(std::move(wp));
    if (tp) factory.Append(*tp, false);
  }
  task->UpdateGeometry();
  return task;
}

static void zustand(OtOut &o, Fall &f) {
  TaskManager &tm = *f.tm;
  {
    const auto wp = f.ptm->GetActiveWaypoint();
    o.u(wp ? wp->id : 0);
  }
  {
    const OrderedTaskSettings s = f.ptm->GetOrderedTaskSettings();
    const auto &sc = s.start_constraints;
    o.b(sc.open_time_span.GetStart().IsValid());
    o.u(sc.open_time_span.GetStart().IsValid() ? sc.open_time_span.GetStart().GetMinuteOfDay() : 0);
    o.b(sc.open_time_span.GetEnd().IsValid());
    o.u(sc.open_time_span.GetEnd().IsValid() ? sc.open_time_span.GetEnd().GetMinuteOfDay() : 0);
    o.u((unsigned)sc.pev_start); o.u((unsigned)sc.pev_open); o.u((unsigned)sc.pev_closed);
    o.b(sc.require_arm); o.b(sc.score_exit); o.b(sc.fai_finish); o.b(s.finish_constraints.fai_finish);
    o.u((unsigned)s.aat_min_time.count());
  }
  {
    TaskAdvance &a = tm.SetTaskAdvance();
    o.u((unsigned)a.GetState()); o.b(a.IsArmed()); o.b(a.NeedToArm());
  }
  OrderedTask &ot = *tm.ordered_task;
  o.u(ot.TaskSize()); o.u(ot.GetActiveIndex()); o.u((unsigned)ot.GetFactoryType());
  for (unsigned i = 0; i < ot.TaskSize(); ++i) {
    const OrderedTaskPoint &p = ot.GetTaskPoint(i);
    o.u(p.GetWaypointPtr()->id); o.u((unsigned)p.GetType());
    o.b(p.HasEntered()); o.b(p.HasExited());
    o.d(p.HasEntered() ? p.GetEnteredState().time.ToDuration().count() : 0.0);
    o.d(p.HasExited() ? p.GetExitedState().time.ToDuration().count() : 0.0);
    o.b(p.HasSampled());
    const auto &sp = p.GetSearchPoints();
    o.u((unsigned)sp.size());
    for (const auto &x : sp) o.gp(x.GetLocation());
    o.d(p.GetElevation());
    if (p.GetType() == TaskPointType::AAT) {
      const AATPoint &a = static_cast<const AATPoint &>(p);
      o.b(a.IsTargetLocked()); o.gp(a.GetTargetLocation());
    }
  }
  /* leere Aufgabe: GetAATTaskPoint greift im Original ins Leere (size() - 1 läuft um), daher nicht abfragen */
  for (unsigned i = 0; ot.TaskSize() > 0 && i <= ot.TaskSize(); ++i) {
    o.b(tm.TargetIsLocked(i));
    const GeoPoint g = tm.GetLocationTarget(i);
    o.b(g.IsValid());
    if (g.IsValid()) o.gp(g);
  }
  {
    const auto clone = f.ptm->TaskClone();
    o.u(clone->TaskSize()); o.u((unsigned)clone->GetFactoryType());
    for (unsigned i = 0; i < clone->TaskSize(); ++i) {
      const OrderedTaskPoint &p = clone->GetTaskPoint(i);
      o.u(p.GetWaypointPtr()->id); o.u((unsigned)p.GetType()); o.d(p.GetElevation());
    }
  }
  tm_state(o, tm, f.ev);
}

int main() {
  std::unique_ptr<Fall> f;
  std::string line;
  while (std::getline(std::cin, line)) {
    Tok in(line);
    const std::string op = in.s();
    if (op.empty()) continue;
    OtOut o;
    if (op == "neu") {
      if (f) f->ptm.reset();
      f = std::make_unique<Fall>();
      const unsigned fac = in.u();
      f->nwp = in.u();
      lies_wegpunkte(in, f->wps, f->nwp);
      const unsigned ntp = in.u();
      f->tb.SetDefaults();
      f->tb.sector_defaults.start_radius = in.n();
      f->tb.sector_defaults.turnpoint_radius = in.n();
      f->tb.sector_defaults.finish_radius = in.n();
      OrderedTaskSettings ots;
      ots.SetDefaults();
      ots.start_constraints.require_arm = in.u() != 0;
      ots.start_constraints.score_exit = in.u() != 0;
      ots.start_constraints.fai_finish = in.u() != 0;
      ots.finish_constraints.fai_finish = in.u() != 0;
      ots.start_constraints.max_height = in.u();
      ots.aat_min_time = std::chrono::duration<unsigned>(in.u());
      const bool terrain = in.u() != 0;
      const unsigned tmode = in.u();
      const double mc = in.n();
      f->tm = mk_args<TaskManager>(f->tb, f->wps);
      f->ptm = std::make_unique<ProtectedTaskManager>(*f->tm, f->tb);
      f->tm->SetTaskEvents(f->ev);
      /* der Konstruktor lässt common_stats uninitialisiert; die App setzt beim Start zurück (GlideComputer::ResetFlight) */
      f->ptm->Reset();
      f->prp = std::make_unique<ProtectedRoutePlanner>(f->glue, f->airspaces, nullptr);
      if (terrain) {
        f->terr = new RasterTerrain();
        build_map(f->terr->map, 128, 128, 32, 32, 0xffff, tmode, 9.0, 11.0, 49.0, 51.0);
        f->prp->SetTerrain(f->terr);
      }
      GlidePolar gp(mc);
      f->ptm->SetGlidePolar(gp);
      const auto task = bau_aufgabe(*f, fac, ntp, 1, ots);
      o.b(f->ptm->TaskCommit(*task));
      f->last.Reset();
    } else if (op == "polar") {
      const double mc = in.n(), bugs = in.n(), ballast = in.n();
      const bool valid = in.u() != 0;
      GlidePolar gp = valid ? GlidePolar(mc, bugs, ballast) : GlidePolar::Invalid();
      f->ptm->SetGlidePolar(gp);
    } else if (op == "span") {
      const int a = in.i(), b = in.i();
      const auto rt = [](int m) { return m < 0 ? RoughTime::Invalid() : RoughTime::FromMinuteOfDay(m); };
      f->ptm->SetStartTimeSpan(RoughTimeSpan(rt(a), rt(b)));
    } else if (op == "pev") {
      const int a = in.i(), b = in.i(), c = in.i();
      f->ptm->SetPevStartTimes(a, b, c);
    } else if (op == "lock") {
      const unsigned idx = in.u();
      const bool l = in.u() != 0;
      o.b(f->ptm->TargetLock(idx, l));
    } else if (op == "inc") {
      f->ptm->IncrementActiveTaskPoint(in.i());
    } else if (op == "incarm") {
      f->ptm->IncrementActiveTaskPointArm(in.i());
    } else if (op == "goto") {
      o.b(f->ptm->DoGoto(f->wps.LookupId(in.u())));
    } else if (op == "commit") {
      const unsigned var = in.u(), pos = in.u(), wpid = in.u(), flag = in.u();
      auto task = f->ptm->TaskClone();
      if (var == 1) {
        o.b(task->GetFactory().Remove(pos, false));
      } else if (var == 2) {
        auto tp = task->GetFactory().CreateIntermediate(f->wps.LookupId(wpid));
        o.b(tp && task->GetFactory().Insert(*tp, pos, false));
      } else if (var == 3) {
        task = bau_aufgabe(*f, flag ? 1 : 0, 2 + pos % 4, wpid, f->ptm->GetOrderedTaskSettings());
      } else if (var == 4) {
        OrderedTaskSettings s = task->GetOrderedTaskSettings();
        s.start_constraints.require_arm = flag != 0;
        s.aat_min_time = std::chrono::duration<unsigned>(wpid * 600);
        s.finish_constraints.fai_finish = (pos & 1) != 0;
        s.start_constraints.fai_finish = (pos & 1) != 0;
        task->SetOrderedTaskSettings(s);
      }
      task->UpdateGeometry();
      o.b(f->ptm->TaskCommit(*task));
    } else if (op == "reset") {
      f->ptm->Reset();
    } else if (op == "resettask") {
      f->ptm->ResetTask();
    } else if (op == "abort") {
      f->tm->Abort();
    } else if (op == "resume") {
      f->tm->Resume();
    } else if (op == "setactive") {
      f->tm->SetActiveTaskPoint(in.u());
    } else if (op == "arm") {
      const unsigned m = in.u();
      TaskAdvance &a = f->tm->SetTaskAdvance();
      if (m == 2) o.b(a.ToggleArmed());
      else a.SetArmed(m != 0);
    } else if (op == "target") {
      const unsigned idx = in.u();
      const GeoPoint g = in.geo();
      const bool ov = in.u() != 0;
      o.b(f->tm->SetTarget(idx, g, ov));
    } else if (op == "route") {
      const bool on = in.u() != 0;
      f->ptm->SetRoutePlanner(on ? f->prp.get() : nullptr);
    } else if (op == "reach") {
      const GeoPoint g = in.geo();
      const double alt = in.n();
      const int ceil = (int)in.n();
      const bool solve = in.u() != 0;
      if (f->terr) {
        RoutePlannerConfig cfg;
        cfg.SetDefaults();
        cfg.reach_calc_mode = RoutePlannerConfig::ReachMode::TURNING;
        const GlidePolar &gp = f->tm->GetGlidePolar();
        if (gp.IsValid()) {
          f->prp->SetPolars(f->tb.glide, cfg, gp, gp, SpeedVector::Zero(), 0);
          f->prp->SolveReach(AGeoPoint(g, alt), cfg, ceil, solve);
        }
      }
      o.b(f->prp->IsTerrainReachEmpty());
    } else if (op == "fly") {
      const GeoPoint g = in.geo();
      const double alt = in.n(), t = in.n(), gs = in.n(), track = in.n(), wb = in.n(), ws = in.n();
      const bool idle = in.u() != 0;
      AircraftState s;
      s.Reset();
      s.location = g;
      s.altitude = alt;
      s.altitude_agl = alt - 200;
      s.working_band_fraction = 0.5;
      s.time = TimeStamp{FloatDuration{t}};
      s.ground_speed = gs;
      s.true_airspeed = gs;
      s.vario = 0;
      s.netto_vario = 0;
      s.g_load = 1;
      s.track = Angle::Degrees(track);
      s.wind = SpeedVector(Angle::Degrees(wb), ws);
      s.flying = true;
      if (f->last.time.IsDefined() == false) f->last = s;
      o.b(f->tm->Update(s, f->last));
      /* Original-UB: AATIsoline dereferenziert GetPrevious()/GetNext() ungeprüft; ist der aktive AAT-Punkt der
         erste oder letzte der Aufgabe, stürzt UpdateIdle ab (im Port: Panik an derselben Stelle). Auslassen. */
      if (idle) {
        const OrderedTask &ot = *f->tm->ordered_task;
        const unsigned ai = ot.GetActiveIndex();
        const bool randpunkt = f->tm->GetMode() == TaskType::ORDERED && ai < ot.TaskSize() &&
          ot.GetTaskPoint(ai).GetType() == TaskPointType::AAT && (ai == 0 || ai + 1 == ot.TaskSize());
        if (!randpunkt) o.b(f->tm->UpdateIdle(s));
      }
      f->last = s;
    } else if (op != "abfrage") {
      std::printf("unbekannt %s\n", op.c_str());
      return 2;
    }
    zustand(o, *f);
    std::printf("%s %s\n", op.c_str(), o.s.c_str());
    std::fflush(stdout);
  }
  return 0;
}
