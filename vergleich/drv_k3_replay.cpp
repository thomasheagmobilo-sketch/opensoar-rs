// Referenz-Treiber k3_replay: ruft die ORIGINAL-Quellen src/Replay/{AircraftSim,CatmullRomInterpolator,IgcReplay,
// NmeaReplay,Replay,DemoReplayGlue} auf (Uhr/Timer/Blackboard/Logger/Datei aus ref/k3_stub).
#include "k3w_common.hpp"

#include "Engine/Task/TaskManager.hpp"
#include "Engine/Task/TaskBehaviour.hpp"
#include "Engine/Waypoint/Waypoints.hpp"
#include "GlideSolvers/GlidePolar.hpp"
#include "Blackboard/DeviceBlackboard.hpp"
#include "Logger/Logger.hpp"
#include "Task/ProtectedTaskManager.hpp"
#include "Interface.hpp"

#include "Replay/AircraftSim.cpp"
#include "Replay/TaskAutoPilot.cpp"
#include "Replay/DemoReplay.cpp"
#include "Replay/DemoReplayGlue.cpp"
#include "Replay/IgcReplay.cpp"
#include "Replay/NmeaReplay.cpp"
#include "Replay/Replay.cpp"
#include "Replay/CatmullRomInterpolator.hpp"

static void set_device(const std::string &name) {
  CommonInterface::GetSystemSettings().devices[0].driver_name = name.c_str();
}

static void run_reader(AbstractReplay &r) {
  NMEAInfo *data = zeroed<NMEAInfo>();
  data->Reset();
  for (int n = 0; n < 100000; ++n) {
    const bool ok = r.Update(*data);
    B(ok);
    if (!ok) break;
    SP(); DI(*data); SP();
  }
}

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    const std::string c = read_hex_line_tokens(line);
    if (c.empty()) continue;
    ti = 1;
    std::printf("%s ", c.c_str());
    if (c == "sim") {
      AircraftSim *sim = zeroed<AircraftSim>();
      const GeoPoint a = GP(), b = GP();
      const double alt = N();
      sim->Start(a, b, alt);
      const double ws = N();
      const Angle wd = AN();
      sim->GetState().true_airspeed = N();
      sim->GetState().vario = N();
      sim->SetWind(ws, wd);
      DA(sim->GetState()); SP(); DA(sim->GetLastState());
      const unsigned n = UIN();
      for (unsigned i = 0; i < n; ++i) {
        const Angle h = AN();
        const double ts = N();
        const bool r = sim->Update(h, FloatDuration{ts});
        SP(); B(r); SP(); DA(sim->GetState()); SP(); DA(sim->GetLastState());
      }
      SP(); DT(sim->GetTime());
    } else if (c == "cat") {
      CatmullRomInterpolator cri(FloatDuration{N()});
      const unsigned n = UIN();
      for (unsigned i = 0; i < n; ++i) {
        const unsigned op = UIN();
        if (op == 0) {
          cri.Reset();
          SP(); B(cri.Ready());
        } else if (op == 1) {
          const double t = N();
          const GeoPoint p = GP();
          const double al = N(), pa = N();
          cri.Update(TimeStamp{FloatDuration{t}}, p, al, pa);
          SP(); B(cri.Ready());
        } else {
          const TimeStamp tq{FloatDuration{N()}};
          SP(); B(cri.Ready()); B(cri.NeedData(tq));
          if (cri.Ready()) {
            SP(); DT(cri.GetMinTime()); SP(); DT(cri.GetMaxTime());
            const auto r = cri.Interpolate(tq);
            SP(); DT(r.time); SP(); PR(r.location); SP(); D(r.gps_altitude); SP(); D(r.baro_altitude);
            const GeoVector v = cri.GetVector(tq);
            SP(); D(v.distance); SP(); D(v.bearing.Native());
          }
        }
      }
    } else if (c == "igc") {
      k3_file_content = unhex(tk[ti++]);
      IgcReplay r(std::make_unique<FileLineReaderA>(Path("x.igc")));
      run_reader(r);
    } else if (c == "nmea") {
      set_device(tk[ti++]);
      k3_file_content = unhex(tk[ti++]);
      NmeaReplay r(std::make_unique<FileLineReaderA>(Path("x.nmea")),
                   CommonInterface::GetSystemSettings().devices[0]);
      run_reader(r);
    } else if (c == "demo") {
      /* demo navalt lon lat tv talt wbear wnorm nsteps */
      DeviceBlackboard bb;
      bb.SetBasic().nav_altitude = N();
      bb.SetBasic().location = GP();
      bb.SetCalculated().terrain_valid = IB();
      bb.SetCalculated().terrain_altitude = N();
      const double wb = N(), wn = N();
      bb.SetCalculated().wind_available.Update(TimeStamp{FloatDuration{1}});
      bb.SetCalculated().wind = SpeedVector(Angle::Native(wb), wn);
      TaskBehaviour tb; tb.SetDefaults();
      Waypoints wps; wps.Optimise();
      TaskManager &tm = *new (std::calloc(1, sizeof(TaskManager))) TaskManager(tb, wps);   /* nullgefuellt: TaskStats bleibt sonst unbestimmt */
      GlidePolar gp(0, 1, 0); gp.SetMC(1.0);
      tm.SetGlidePolar(gp);
      tm.Reset();
      ProtectedTaskManager ptm(tm);
      DemoReplayGlue &dr = *new (std::calloc(1, sizeof(DemoReplayGlue))) DemoReplayGlue(bb, ptm);
      D(tm.GetGlidePolar().GetVBestLD()); SP(); D(tm.GetGlidePolar().GetVMin()); SP(); D(tm.GetGlidePolar().SinkRate(20.0)); SP();
      D(tm.GetStats().current_leg.solution_remaining.v_opt); SP();
      NMEAInfo *data = zeroed<NMEAInfo>();
      data->Reset();
      const unsigned n = UIN();
      for (unsigned i = 0; i < n; ++i) {
        const bool ok = dr.Update(*data);
        B(ok); SP(); DI(*data); SP();
        if (!ok) break;
      }
    } else if (c == "rep") {
      /* rep dev navalt lon lat tv talt wbear wnorm hexfile nops {S hexpath | T ns | C scale | F delta | X}* */
      set_device(tk[ti++]);
      DeviceBlackboard bb;
      bb.SetBasic().nav_altitude = N();
      bb.SetBasic().location = GP();
      bb.SetCalculated().terrain_valid = IB();
      bb.SetCalculated().terrain_altitude = N();
      const double wb = N(), wn = N();
      bb.SetCalculated().wind_available.Update(TimeStamp{FloatDuration{1}});
      bb.SetCalculated().wind = SpeedVector(Angle::Native(wb), wn);
      k3_file_content = unhex(tk[ti++]);
      TaskBehaviour tb; tb.SetDefaults();
      Waypoints wps; wps.Optimise();
      TaskManager &tm = *new (std::calloc(1, sizeof(TaskManager))) TaskManager(tb, wps);   /* nullgefuellt: TaskStats bleibt sonst unbestimmt */
      GlidePolar gp(0, 1, 0); gp.SetMC(1.0);
      tm.SetGlidePolar(gp);
      tm.Reset();
      ProtectedTaskManager ptm(tm);
      Logger logger;
      Replay &rp = *new (std::calloc(1, sizeof(Replay))) Replay(bb, &logger, ptm);   /* nullgefuellt: next_data hat nach Reset() sonst unbestimmte Felder */
      const unsigned n = UIN();
      for (unsigned i = 0; i < n; ++i) {
        const std::string op = tk[ti++];
        std::printf("| %s ", op.c_str());
        const unsigned m0 = bb.merges;
        k3_sched_ns = -2;
        if (op == "S") {
          const std::string p = unhex(tk[ti++]);
          rp.Start(Path(p.c_str()));
        } else if (op == "T") {
          k3_fake_now_ns = LL();
          rp.OnTimer();
          const bool pub = bb.merges != m0;
          B(pub); SP();
          if (pub) { DI(bb.SetReplayState()); SP(); }
        } else if (op == "C") {
          rp.SetTimeScale(N());
        } else if (op == "F") {
          B(rp.FastForward(FloatDuration{N()})); SP();
        } else if (op == "X") {
          rp.Stop();
        }
        B(rp.IsActive()); SP(); DT(rp.GetVirtualTime()); SP(); D(rp.GetTimeScale()); SP();
        U(std::strlen(rp.GetFilename().c_str())); SP(); S(k3_sched_ns); SP(); U(bb.stops); SP(); U(logger.cleared);
      }
    }
    std::printf("\n");
  }
  return 0;
}
