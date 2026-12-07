// Referenz-Treiber k3_demo: DemoReplayGlue/DemoReplay/TaskAutoPilot/TaskAccessor mit echter Aufgabe (OrderedTask im TaskManager).
// Nach jedem Demo-Schritt rechnet der Treiber wie die Rechenschleife: tm.Update(state, last) und tm.UpdateIdle(state).
#include "k3w_common.hpp"

#include "Engine/Task/TaskManager.hpp"
#include "Engine/Task/TaskBehaviour.hpp"
#include "Engine/Task/TaskEvents.hpp"
#include "Engine/Task/Ordered/OrderedTask.hpp"
#include "Engine/Task/Ordered/Settings.hpp"
#include "Engine/Task/Ordered/Points/ASTPoint.hpp"
#include "Engine/Task/Ordered/Points/AATPoint.hpp"
#include "Engine/Task/Ordered/Points/FinishPoint.hpp"
#include "Engine/Task/Ordered/Points/StartPoint.hpp"
#include "Engine/Task/ObservationZones/CylinderZone.hpp"
#include "Engine/Task/ObservationZones/SymmetricSectorZone.hpp"
#include "Engine/Task/ObservationZones/LineSectorZone.hpp"
#include "Engine/Task/Stats/ElementStat.hpp"
#include "Engine/Task/Stats/TaskStats.hpp"
#include "Engine/Waypoint/Waypoints.hpp"
#include "GlideSolvers/GlidePolar.hpp"
#include "Blackboard/DeviceBlackboard.hpp"
#include "Task/ProtectedTaskManager.hpp"

#include "Replay/AircraftSim.cpp"
#include "Replay/TaskAutoPilot.cpp"
#include "Replay/DemoReplay.cpp"
#include "Replay/DemoReplayGlue.cpp"

struct NoEvents final : TaskEvents {
  void EnterTransition(const TaskWaypoint &) noexcept override {}
  void ExitTransition(const TaskWaypoint &) noexcept override {}
  void ActiveAdvanced(const TaskWaypoint &, int) noexcept override {}
  void RequestArm(const TaskWaypoint &) noexcept override {}
  void TaskStart() noexcept override {}
  void TaskFinish() noexcept override {}
};

static WaypointPtr make_wp(const GeoPoint &loc, unsigned id) {
  auto wp = std::make_shared<Waypoint>(loc);
  wp->elevation = (id * 350) % 1700;
  wp->has_elevation = true;
  wp->id = id;
  return wp;
}

static std::unique_ptr<OrderedTaskPoint>
make_leg_point(const GeoPoint &loc, double radius, unsigned id, TaskPointType type, const TaskBehaviour &tb,
               const OrderedTaskSettings &settings, unsigned kind) {
  std::unique_ptr<OrderedTaskPoint> p;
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
    p = std::make_unique<StartPoint>(make_oz(), make_wp(loc, id), tb, c);
    break;
  }
  case TaskPointType::FINISH: {
    FinishConstraints c = settings.finish_constraints;
    p = std::make_unique<FinishPoint>(make_oz(), make_wp(loc, id), tb, c);
    break;
  }
  default:
    if (kind & 1)
      p = std::make_unique<AATPoint>(make_oz(), make_wp(loc, id), tb);
    else
      p = std::make_unique<ASTPoint>(make_oz(), make_wp(loc, id), tb, false);
    break;
  }
  p->SetOrderedTaskSettings(settings);
  return p;
}

static void DE(const TaskAutoPilot &ap) {
  D(ap.heading.Native()); SP(); U(ap.awp); SP(); U((unsigned)ap.acstate);
}

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    const std::string c = read_hex_line_tokens(line);
    if (c.empty()) continue;
    ti = 1;
    std::printf("%s ", c.c_str());
    if (c == "demo") {
      /* demo mc bugs ballast aatmin maxspeed maxheight minfinish n {lon lat rad kind}*n | navalt lon lat tv talt wbear wnorm nsteps nidle noise ptype */
      const double mc = N(), bugs = N(), ballast = N();
      TaskBehaviour tb; tb.SetDefaults();
      tb.task_type_default = static_cast<TaskFactoryType>(UIN());
      OrderedTaskSettings settings; settings.SetDefaults();
      settings.aat_min_time = std::chrono::duration<unsigned>(UIN());
      settings.start_constraints.max_speed = N();
      settings.start_constraints.max_height = UIN();
      settings.finish_constraints.min_height = UIN();
      settings.start_constraints.require_arm = IB();
      const unsigned np = UIN();
      GlidePolar gp(0, bugs, ballast); gp.SetMC(mc);
      auto task = std::make_unique<OrderedTask>(tb);
      task->SetOrderedTaskSettings(settings);
      std::vector<std::unique_ptr<OrderedTaskPoint>> pts;
      for (unsigned i = 0; i < np; ++i) {
        const GeoPoint pp = GP();
        const double rad = N();
        const unsigned kind = UIN();
        const TaskPointType type = i == 0 ? TaskPointType::START
          : (i + 1 == np ? TaskPointType::FINISH : ((kind & 1) ? TaskPointType::AAT : TaskPointType::AST));
        pts.push_back(make_leg_point(pp, rad, i + 1, type, tb, settings, kind));
        task->Append(*pts.back());
      }
      task->UpdateGeometry();
      DeviceBlackboard bb;
      bb.SetBasic().nav_altitude = N();
      bb.SetBasic().location = GP();
      bb.SetCalculated().terrain_valid = IB();
      bb.SetCalculated().terrain_altitude = N();
      const double wb = N(), wn = N();
      bb.SetCalculated().wind_available.Update(TimeStamp{FloatDuration{1}});
      bb.SetCalculated().wind = SpeedVector(Angle::Native(wb), wn);
      const unsigned nsteps = UIN(), nidle = UIN();
      const unsigned pflags = UIN(); const double sf = N(); const unsigned mode = UIN(); const unsigned swstep = UIN(), swmode = UIN();
      Waypoints wps; wps.Optimise();
      TaskManager &tm = *new (std::calloc(1, sizeof(TaskManager))) TaskManager(tb, wps);
      NoEvents ev;
      tm.SetTaskEvents(ev);
      tm.SetGlidePolar(gp);
      tm.Reset();
      std::printf("%d ", (int)tm.Commit(*task));
      const_cast<OrderedTask &>(tm.GetOrderedTask()).UpdateGeometry();
      if (mode == 1) tm.Abort();
      else if (mode == 2) { GeoPoint gl = bb.Basic().location; gl.longitude = gl.longitude + Angle::Native(0.002); gl.latitude = gl.latitude + Angle::Native(0.001); B(tm.DoGoto(make_wp(gl, 99))); SP(); }
      ProtectedTaskManager ptm(tm);
      DemoReplayGlue &dr = *new (std::calloc(1, sizeof(DemoReplayGlue))) DemoReplayGlue(bb, ptm);
      if (pflags & 1) dr.parms.SetIdeal();
      if (pflags & 2) dr.parms.goto_target = true;
      if (pflags & 4) dr.parms.enable_bestcruisetrack = true;
      if (pflags & 8) dr.autopilot.SetSpeedFactor(sf);
      if (pflags & 16) dr.parms.turn_speed = 400;
      NMEAInfo *data = zeroed<NMEAInfo>();
      data->Reset();
      AircraftState last{};
      bool have_last = false;
      for (unsigned i = 0; i < nsteps; ++i) {
        if (i == swstep) {
          if (swmode == 1) tm.Abort();
          else if (swmode == 2) { GeoPoint gl = bb.Basic().location; gl.longitude = gl.longitude + Angle::Native(0.004); B(tm.DoGoto(make_wp(gl, 98))); }
          else if (swmode == 3) tm.Resume();
          SP();
        }
        const bool ok = dr.Update(*data);
        B(ok); SP(); DI(*data); SP(); DE(dr.autopilot); SP(); DA(dr.aircraft.GetState()); SP();
        D(dr.aircraft.GetState().netto_vario); SP();
        if (!ok) break;
        const AircraftState st = dr.aircraft.GetState();
        if (!have_last) { last = st; have_last = true; }
        B(tm.Update(st, last));
        const OrderedTask &ot = tm.GetOrderedTask();
        const bool ub_exit = ot.TaskSize() == 0 || (ot.GetPoint(0).HasEntered() && !ot.GetPoint(0).HasExited());
        for (unsigned m = 0; m < nidle; ++m) B(ub_exit ? false : tm.UpdateIdle(st));
        last = st;
        { TaskAccessor ta(tm, 300.0);
          SP(); B(ta.IsOrdered()); B(ta.IsEmpty()); B(ta.IsFinished()); B(ta.IsStarted()); SP(); U(ta.size()); SP();
          B(ta.HasEntered(0)); B(ta.HasEntered(1)); B(ta.HasEntered(5)); SP();
          D(ta.GetTargetHeight()); SP(); D(ta.GetRemainingAltitudeDifference()); SP(); U(ta.GetActiveTaskPointIndex()); }
        SP(); U(tm.GetActiveTaskPointIndex()); SP(); B(tm.GetStats().task_finished); SP();
        B(tm.GetStats().start.HasStarted()); SP();
        D(tm.GetStats().current_leg.solution_remaining.v_opt); SP();
        D(tm.GetStats().total.solution_remaining.altitude_difference); SP();
        D(tm.GetStats().current_leg.remaining.IsDefined() ? tm.GetStats().current_leg.remaining.GetDistance() : -1.0); SP();
      }
    }
    std::printf("\n");
  }
  return 0;
}
