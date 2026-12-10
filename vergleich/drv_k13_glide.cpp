// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber k13_glide: ORIGINAL GlideComputer.cpp (+ Blackboard, Interface, TaskComputer, RouteComputer, ProtectedTaskManager,
// ProtectedRoutePlanner, RoutePlannerGlue, AirData, Trace, Contest, Stats, Log, ConditionMonitors, Warning) direkt eingebunden.
// Ablauf je Schritt: Uhr vorstellen, ReadBlackboard/ReadComputerSettings, optional ResetFlight, ProcessGPS(force), optional ProcessIdle/Exhaustive.
// Kopf: glide nwp (lat lon elev has_elev type)* polar_kind bugs ballast circ zig ext wave cthr rthr utc_min aeff has_terrain seed
//       goto_idx team_ref tc_b tc_d (- -: kein Team-Code) map_mode map_mask map_lonmin map_lonmax map_latmin map_latmax
//       rmode reach safe_t safe_a nsteps
// Schritt: Standardschritt (siehe k1_common.hpp) + x[0..5] + xf + 6 Datumszahlen + dt_ns + opx
//   opx: 1 ProcessIdle 2 ProcessExhaustive 4 force 8 ResetFlight(true) 16 ResetFlight(false) 32 Expire 64 ClearAirspaces 128 SetContestIncremental(true) (false verletzt im Solver die Annahme incremental) 512 Initialise
#define EstimateThermalBase EstimateThermalBaseK12
#include "k13_common.hpp"
#include "Engine/Task/Ordered/OrderedTask.hpp"
#include "Engine/Task/Factory/AbstractTaskFactory.hpp"
#include "Engine/Task/Ordered/Points/StartPoint.hpp"
#include "Engine/Task/Ordered/Points/FinishPoint.hpp"
#include "Engine/Task/Ordered/Points/IntermediatePoint.hpp"
#include "Engine/Task/Stats/StartStats.cpp"
#include "Engine/GlideSolvers/GlueGlideState.cpp"   // Bibliotheksfassung hat assert aktiv; Original laeuft mit NDEBUG (hier noassert)
#include "Engine/Trace/Trace.cpp"
#include "Engine/Contest/Solvers/TraceManager.cpp"
#include "Engine/Contest/Solvers/ContestDijkstra.cpp"
#include "Engine/Contest/Solvers/TriangleContest.cpp"
#include "Engine/Contest/Solvers/OLCLeague.cpp"
#include "Computer/ThermalBase.cpp"
#include "Computer/GlideComputerAirData.cpp"
#include "Computer/GlideComputerBlackboard.cpp"
#include "Computer/GlideComputer.cpp"
#include "Computer/GlideComputerInterface.cpp"
#include "Computer/Events.cpp"
#include "Blackboard/BlackboardListener.cpp"
#include "Computer/TaskComputer.cpp"
#include "Computer/RouteComputer.cpp"
#include "Computer/TraceComputer.cpp"
#include "Computer/ContestComputer.cpp"
#include "Task/ProtectedTaskManager.cpp"
#include "Task/ProtectedRoutePlanner.cpp"
#include "Task/RoutePlannerGlue.cpp"
#include "FlightStatistics.cpp"
#include "Computer/StatsComputer.cpp"
#include "Computer/LogComputer.cpp"
#include "Computer/ConditionMonitor/ConditionMonitor.cpp"
#include "Computer/ConditionMonitor/ConditionMonitorWind.cpp"
#include "Computer/ConditionMonitor/ConditionMonitorFinalGlide.cpp"
#include "Computer/ConditionMonitor/ConditionMonitorSunset.cpp"
#include "Computer/ConditionMonitor/ConditionMonitorAATTime.cpp"
#include "Computer/ConditionMonitor/ConditionMonitorGlideTerrain.cpp"
#include "Computer/ConditionMonitor/ConditionMonitorLandableReachable.cpp"
#include "Computer/ConditionMonitor/ConditionMonitors.cpp"
#include "Computer/ConditionMonitor/AirspaceEnterMonitor.cpp"
#include "Computer/ConditionMonitor/MoreConditionMonitors.cpp"
#include "Computer/WarningComputer.cpp"
#include "Airspace/ProtectedAirspaceWarningManager.cpp"
#include "TeamCode/TeamCode.cpp"
#include "Engine/Task/TaskManager.hpp"
#include "Engine/Waypoint/Waypoints.hpp"
#include "Engine/Waypoint/Waypoint.hpp"
#include "Engine/Airspace/Airspaces.hpp"
#include "Engine/GlideSolvers/GlidePolar.hpp"
#include "Computer/Wind/Settings.hpp"
#include "Geo/SpeedVector.hpp"
#include "Geo/GeoVector.hpp"
#include "Terrain/RasterTerrain.hpp"
#include "Terrain/jasper/jas_seq.h"
#include "time/Zone.hxx"
#include "TeamCode/Settings.hpp"
#include "Airspace/AirspaceComputerSettings.hpp"
#include "Computer/ThermalRecency.hpp"
#include "NMEA/ClimbHistory.hpp"
#include <cmath>
#include <memory>
#include <sstream>
int GetTimeZoneOffset() noexcept { return 0; }
void AirspaceComputerSettings::SetDefaults() {}
static void gp(std::string &o, const GeoPoint &g) { k1_loc(o, g); }
static void hist(std::string &o, TraceVariableHistory h) {
  uint64_t hh = 0; long long cnt = 0;
  while (!h.empty()) { hh = k1_mix(hh, h.shift()); cnt++; }
  k1_i(o, cnt); k1_i(o, (long long)(hh >> 1));
}
static void band(std::string &o, const ThermalBand &b) {
  k1_d(o, b.h_min); k1_d(o, b.dh); k1_i(o, b.slices.size()); uint64_t hh = 0;
  for (size_t r = 0; r < b.slices.size(); r++) { auto &s = b.slices[r];
    hh = k1_mix(hh, s.w_t); hh = k1_mix(hh, s.w_n); hh = k1_mix(hh, s.n);
    hh = k1_mix(hh, s.time.count()); hh = k1_mix(hh, s.dt.count());
    if (getenv("DBGB")) { k1_d(o, s.w_t); k1_d(o, s.w_n); k1_d(o, s.n); k1_d(o, s.time.count()); k1_d(o, s.dt.count()); } }
  k1_i(o, (long long)(hh >> 1));
}

static void winfo(std::string &o, const WaveInfo &w) {
  gp(o, w.location); gp(o, w.a); gp(o, w.b); k1_ang(o, w.normal); k1_ts(o, w.time);
}

static void sv(std::string &o, const SpeedVector &v) { k1_ang(o, v.bearing); k1_d(o, v.norm); }
static void climb(std::string &o, const OneClimbInfo &c) {
  k1_ts(o, c.start_time); k1_ts(o, c.end_time); k1_d(o, c.duration.count()); k1_d(o, c.gain); k1_d(o, c.start_altitude); k1_d(o, c.lift_rate);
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

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream in(line);
    std::string typ; in >> typ;
    unsigned nwp; in >> nwp;
    Waypoints wps;
    for (unsigned k = 0; k < nwp; k++) {
      std::string a, b, c; unsigned he, ty; in >> a >> b >> c >> he >> ty;
      Waypoint w(k1_geo(k1_h2d(a), k1_h2d(b)));
      w.elevation = k1_h2d(c); w.has_elevation = he != 0; w.type = (Waypoint::Type)ty; w.id = 0; w.flat_location = FlatGeoPoint(0, 0);
      wps.Append(std::move(w));
    }
    wps.Optimise();
    unsigned pk, circ, zig, ext, wave_en, aeff, has_terrain, n, goto_idx, rmode, reach, mmode, mmask; int utc_min, team_ref;
    unsigned cen, cpred, ctype, chand, tfid; std::string bugs, ballast, cthr, rthr, tcb, tcd, lo0, lo1, la0, la1, sft, sfa; unsigned long long seed;
    in >> pk >> bugs >> ballast >> circ >> zig >> ext >> wave_en >> cthr >> rthr >> utc_min >> aeff >> has_terrain >> seed
       >> goto_idx >> team_ref >> tcb >> tcd >> mmode >> mmask >> lo0 >> lo1 >> la0 >> la1 >> rmode >> reach >> sft >> sfa >> cen >> cpred >> ctype >> chand >> tfid >> n;
    k13_vnow_ns() = 1000000000000000LL;
    k11_events.clear();
    last_team_code_update = PeriodClock();   // Datei-static im Original, in Rust Instanzfeld (je Fall neu)
    auto *terr = new RasterTerrain();
    if (has_terrain) build_map(terr->map, 128, 128, 32, 32, mmask, mmode, k1_h2d(lo0), k1_h2d(lo1), k1_h2d(la0), k1_h2d(la1));
    ComputerSettings settings; std::memset(&settings, 0, sizeof settings);
    settings.task.SetDefaults();
    settings.task.route_planner.SetDefaults();
    settings.task.route_planner.mode = (RoutePlannerConfig::Mode)rmode;
    settings.task.route_planner.reach_calc_mode = (RoutePlannerConfig::ReachMode)reach;
    settings.task.route_planner.safety_height_terrain = k1_h2d(sft);
    settings.task.safety_height_arrival = k1_h2d(sfa);
    settings.team_code.team_code_reference_waypoint = team_ref;
    settings.team_code.team_code.Clear();
    settings.team_code.team_flarm_id = tfid ? FlarmId(tfid) : FlarmId::Undefined();
    settings.features.block_stf_enabled = (seed & 1) != 0; { static const double rg[4] = {0.0, 0.3, 0.6, 0.95}; settings.task.risk_gamma = rg[(seed >> 1) & 3]; }
    // k15: Auto-MC aus Seed-Bits (Bit 8 ein/aus, Bits 9-10 Modus 0 FINALGLIDE, 1 CLIMBAVERAGE, sonst BOTH)
    // k15: Start-/Zielradius der geordneten Aufgabe aus Seed-Bits 11-14 (kleine Zonen: Ziel in kurzen Flugstuecken erreichbar)
    { static const double zr[4] = {1000.0, 1000.0, 400.0, 150.0};
      settings.task.sector_defaults.start_radius = zr[(seed >> 11) & 3];
      settings.task.sector_defaults.finish_radius = zr[(seed >> 13) & 3]; }
    settings.task.auto_mc = ((seed >> 8) & 1) != 0;
    settings.task.auto_mc_mode = ((seed >> 9) & 3) == 0 ? TaskBehaviour::AutoMCMode::FINALGLIDE : (((seed >> 9) & 3) == 1 ? TaskBehaviour::AutoMCMode::CLIMBAVERAGE : TaskBehaviour::AutoMCMode::BOTH);
    settings.contest.enable = cen; settings.contest.predict = cpred; settings.contest.contest = (Contest)ctype; settings.contest.handicap = chand;
    if (tcb != "-") settings.team_code.team_code.Update(Angle::Native(k1_h2d(tcb)), k1_h2d(tcd));
    settings.polar.glide_polar_task = pk ? GlidePolar(1.0, k1_h2d(bugs), k1_h2d(ballast)) : GlidePolar::Invalid();
    settings.wind.circling_wind = circ; settings.wind.zig_zag_wind = zig; settings.wind.external_wind = ext;
    settings.wind.manual_wind_available.Clear();
    settings.wave.enabled = wave_en;
    settings.circling.SetDefaults();
    settings.circling.cruise_to_circling_mode_switch_threshold = std::chrono::duration<double>(k1_h2d(cthr));
    settings.circling.circling_to_cruise_mode_switch_threshold = std::chrono::duration<double>(k1_h2d(rthr));
    settings.utc_offset = RoughTimeDelta::FromMinutes(utc_min);
    settings.average_eff_time = (AverageEffTime)aeff;
    Airspaces airspaces;
    auto *tm = new TaskManager(settings.task, wps);
    auto *ptm = new ProtectedTaskManager(*tm, settings.task);
    GlideComputerTaskEvents task_events;
    tm->SetTaskEvents(task_events);
    auto *gcp = (GlideComputer *)std::memset(::operator new(sizeof(GlideComputer)), 0, sizeof(GlideComputer));
    new (gcp) GlideComputer(settings, wps, airspaces, *ptm, task_events);
    GlideComputer &gc = *gcp;
    if (has_terrain) gc.SetTerrain(terr);
    GlideComputerEvents gev; gev.Reset(); gev.OnComputerSettingsUpdate(settings);
    if (goto_idx >= 4 && nwp >= 2) {
      // geordnete Aufgabe (MAT: Start, Zwischenpunkte, Ziel) aus den Wegpunkten 1..nwp; goto 5 = mit Start nach Ziel-Typ FAI-Ziel
      OrderedTask task(settings.task);
      task.SetFactory(TaskFactoryType::MAT);
      OrderedTaskSettings ots; ots.SetDefaults();
      ots.start_constraints.fai_finish = goto_idx == 5;
      task.SetOrderedTaskSettings(ots);
      auto &factory = task.GetFactory();
      for (unsigned i = 1; i <= nwp; i++) {
        WaypointPtr wp = wps.LookupId(i);
        if (!wp) continue;
        if (i == 1) { auto tp = factory.CreateStart(wp); if (tp) factory.Append(*tp, false); }
        else if (i == nwp) { auto tp = factory.CreateFinish(wp); if (tp) factory.Append(*tp, false); }
        else { auto tp = factory.CreateIntermediate(wp); if (tp) factory.Append(*tp, false); }
      }
      task.UpdateGeometry();
      tm->Commit(task);
    } else if (goto_idx > 0 && goto_idx <= nwp) {
      WaypointPtr wp = wps.LookupId(goto_idx);
      if (wp) tm->DoGoto(std::move(wp));
    }
    ptm->SetGlidePolar(settings.polar.glide_polar_task);
    auto *ad = &gc.air_data_computer;
    auto *calc = &gc.calculated_info;
    auto *basic = mk<MoreData>(); basic->Reset();
    calc->Reset();
    calc->teammate_vector = GeoVector::Zero();
    calc->flight.Reset();
    gc.ResetFlight(true);

    std::string o;
    for (unsigned s = 0; s < n; s++) {
      K1Step st; if (!k1_read_step(in, st)) { o += " FEHLER"; break; }
      double x[6]; std::string t; for (int i = 0; i < 6; i++) { in >> t; x[i] = k1_h2d(t); }
      unsigned xf, dt[6], opx; long long dtns; in >> xf >> dt[0] >> dt[1] >> dt[2] >> dt[3] >> dt[4] >> dt[5] >> dtns >> opx;
      unsigned flm; std::string fla, flo; in >> flm >> fla >> flo;
      k13_vnow_ns() += dtns;
      k1_apply(*basic, st);
      basic->engine_noise_level = (unsigned)st.e[7];
      basic->gps_vario = st.e[0];
      basic->energy_height = st.e[1];
      basic->TE_altitude = st.e[2];
      basic->external_wind = SpeedVector(Angle::Degrees(st.e[3]), st.e[4]);
      settings.wind.manual_wind = SpeedVector(Angle::Degrees(st.e[5]), st.e[6]);
      basic->acceleration.g_load = x[0];
      basic->acceleration.available = st.f2 & 1;
      basic->acceleration.real = (st.f2 >> 1) & 1;
      if ((st.f2 >> 2) & 1) basic->external_wind_available.Update(basic->clock); else basic->external_wind_available.Clear();
      if ((st.f2 >> 3) & 1) settings.wind.manual_wind_available.Update(basic->clock); else settings.wind.manual_wind_available.Clear();
      basic->gps.replay = (st.f2 >> 4) & 1;
      basic->switch_state.flight_mode = (SwitchState::FlightMode)(unsigned)x[5];
      settings.circling.external_trigger_cruise_enabled = (st.f2 >> 10) & 1;
      if ((st.f2 >> 11) & 1) settings.pressure_available.Update(basic->clock); else settings.pressure_available.Clear();
      if ((st.f2 >> 12) & 1) basic->engine_noise_level_available.Update(basic->clock); else basic->engine_noise_level_available.Clear();
      basic->flarm.traffic.list.clear();
      if (flm) {
        FlarmTraffic *ft = basic->flarm.traffic.AllocateTraffic();
        std::memset((void *)ft, 0, sizeof *ft);
        ft->id = flm == 3 ? FlarmId(tfid + 1) : (tfid ? FlarmId(tfid) : FlarmId(99));
        ft->location_available = flm != 2;
        ft->location = k1_geo(k1_h2d(fla), k1_h2d(flo));
      }
      // k13: FLARM-Status aus Seed und Schritt (Events.cpp: Verkehr erscheint/verschwindet, neuer Verkehr)
      if (((seed >> 3) + s) % 5 != 0) basic->flarm.status.available.Update(basic->clock); else basic->flarm.status.available.Clear();
      basic->flarm.status.rx = ((seed >> 5) + s / 3) % 4;
      if ((seed + s) % 3 == 0) basic->flarm.traffic.new_traffic.Update(basic->clock); else basic->flarm.traffic.new_traffic.Clear();
      basic->date_time_utc = BrokenDateTime(dt[0], dt[1], dt[2], dt[3], dt[4], dt[5]);

      // ResetFlight vor ReadBlackboard: NMEAInfo::Reset() setzt im Original die echte steady_clock (UpdateClock), ReadBlackboard ueberschreibt sie danach
      if (opx & 8) gc.ResetFlight(true);
      if (opx & 16) gc.ResetFlight(false);
      if (opx & 512) gc.Initialise();
      if (getenv("K13DBG")) fprintf(stderr, "S%u opx=%u flm=%u t=%.3f lat=%.6f lon=%.6f alt=%.2f fly_pre=%d\n", s, opx, flm, basic->time.ToDuration().count(), basic->location.latitude.Degrees(), basic->location.longitude.Degrees(), basic->nav_altitude, (int)calc->flight.flying);
      gc.ReadBlackboard(*basic);
      gc.ReadComputerSettings(settings);
      // k15: Zusatzaufrufe der oeffentlichen GlideComputer-Schnittstelle (Expire, ClearAirspaces, SetContestIncremental)
      if (opx & 32) gc.Expire();
      if (opx & 64) gc.ClearAirspaces();
      if (opx & 128) gc.SetContestIncremental(true);
      if (getenv("K13DBG")) fprintf(stderr, " gps\n");
      bool idle_due = gc.ProcessGPS((opx & 4) != 0);
      if (getenv("K13DBG")) fprintf(stderr, " idle\n");
      if (opx & 1) gc.ProcessIdle(false);
      if (opx & 2) gc.ProcessExhaustive();
      gev.OnCalculatedUpdate(*basic, *calc);

      auto *fc = &ad->flying_computer; auto *cc = &ad->circling_computer; auto *tl = &ad->thermallocator;
      auto *tb = &ad->thermal_band_computer; auto *ld = &ad->lift_database_computer; auto *wc = &ad->wave_computer;
      auto *wr = &calc->wave; auto &ws = settings.wave;
      std::string o0 = o; o.clear(); o += ";";
      auto &f = calc->flight;
      k1_i(o, f.flying); k1_i(o, f.on_ground); k1_i(o, f.powered); k1_d(o, f.flight_time.count());
      k1_ts(o, f.takeoff_time); gp(o, f.takeoff_location); k1_d(o, f.takeoff_altitude);
      k1_ts(o, f.release_time); k1_ts(o, f.power_on_time); k1_ts(o, f.power_off_time);
      gp(o, f.release_location); gp(o, f.power_on_location); gp(o, f.power_off_location);
      gp(o, f.far_location); k1_d(o, f.far_distance); k1_ts(o, f.landing_time); gp(o, f.landing_location);
      // FlyingComputer
      k1_d(o, fc->stationary_clock.value.count()); k1_d(o, fc->moving_clock.value.count()); k1_d(o, fc->climbing_clock.value.count());
      k1_ts(o, fc->moving_since); gp(o, fc->moving_at); k1_d(o, fc->moving_altitude);
      k1_ts(o, fc->stationary_since); gp(o, fc->stationary_at);
      k1_ts(o, fc->powered_since); gp(o, fc->powered_at); k1_ts(o, fc->unpowered_since); gp(o, fc->unpowered_at);
      k1_d(o, fc->climbing_altitude); k1_ts(o, fc->sinking_since); gp(o, fc->sinking_location); k1_d(o, fc->sinking_altitude);
      k1_d(o, fc->last_ground_altitude);
      // CirclingInfo
      k1_ang(o, calc->turn_rate); k1_ang(o, calc->turn_rate_heading); k1_ang(o, calc->turn_rate_smoothed);
      k1_ang(o, calc->turn_rate_heading_smoothed);
      gp(o, calc->climb_start_location); k1_d(o, calc->climb_start_altitude); k1_d(o, calc->climb_start_altitude_te);
      k1_ts(o, calc->climb_start_time);
      gp(o, calc->cruise_start_location); k1_d(o, calc->cruise_start_altitude); k1_d(o, calc->cruise_start_altitude_te);
      k1_ts(o, calc->cruise_start_time);
      k1_i(o, (long long)calc->turn_mode); k1_i(o, calc->turning); k1_i(o, calc->circling);
      k1_d(o, calc->circling_percentage); k1_d(o, calc->circling_climb_percentage); k1_d(o, calc->noncircling_climb_percentage);
      k1_d(o, calc->time_cruise.count()); k1_d(o, calc->time_circling.count());
      k1_d(o, calc->time_climb_circling.count()); k1_d(o, calc->time_climb_noncircling.count());
      k1_d(o, calc->max_height_gain); k1_d(o, calc->total_height_gain);
      // CirclingComputer
      k1_ang(o, cc->last_track); k1_ang(o, cc->last_heading);
      k1_ts(o, cc->turn_start_time); gp(o, cc->turn_start_location); k1_d(o, cc->turn_start_energy_height);
      k1_d(o, cc->turn_start_altitude); k1_d(o, cc->min_altitude);
      // ThermalLocator
      gp(o, calc->thermal_locator.estimate_location); k1_i(o, calc->thermal_locator.estimate_valid);
      k1_i(o, tl->n_index); k1_i(o, tl->n_points);
      uint64_t hp = 0; for (unsigned r = 0; r < tl->points.size(); r++) { auto &p = tl->points[r];
        hp = k1_mix(hp, p.location.longitude.Native()); hp = k1_mix(hp, p.location.latitude.Native());
        hp = k1_mix(hp, p.loc_drift.x); hp = k1_mix(hp, p.loc_drift.y); hp = k1_mix(hp, p.t_0.ToDuration().count());
        hp = k1_mix(hp, p.w); hp = k1_mix(hp, p.lift_weight); hp = k1_mix(hp, p.recency_weight); }
      k1_i(o, (long long)(hp >> 1));
      // ThermalBand
      band(o, calc->thermal_encounter_band); k1_ts(o, calc->thermal_encounter_band.time_start);
      band(o, calc->thermal_encounter_collection);
      k1_i(o, tb->in_encounter); k1_val(o, tb->last_vario_available);
      // LiftDatabase
      uint64_t hl = 0; for (unsigned r = 0; r < 36; r++) hl = k1_mix(hl, calc->lift_database[r]);
      k1_i(o, (long long)(hl >> 1)); k1_i(o, ld->last_circling); k1_ang(o, ld->last_heading);
      hist(o, calc->trace_history.CirclingAverage);
      // Wave
      k1_i(o, wc->last_enabled); k1_i(o, ws.enabled);
      k1_val(o, wc->last_location_available); k1_val(o, wc->last_netto_vario_available);
      k1_d(o, wc->sinking_clock.value.count());
      auto &ls = wc->ls;
      k1_i(o, ls.sum_n); k1_d(o, ls.sum_xw); k1_d(o, ls.sum_yw); k1_d(o, ls.sum_weights);
      k1_d(o, ls.sum_xxw); k1_d(o, ls.sum_xyw); k1_d(o, ls.m); k1_d(o, ls.b); k1_d(o, ls.sum_error);
      k1_d(o, ls.max_error); k1_d(o, ls.y_ave); k1_d(o, ls.x_mean); k1_d(o, ls.y_mean);
      k1_d(o, ls.x_S); k1_d(o, ls.y_S); k1_d(o, ls.xy_C); k1_d(o, ls.x_var); k1_d(o, ls.y_var); k1_d(o, ls.xy_var);
      if (ls.sum_n > 0) { k1_d(o, ls.GetMinX()); k1_d(o, ls.GetMaxX()); }
      k1_i(o, wc->waves.size());
      for (auto &w : wc->waves) winfo(o, w);
      k1_i(o, wr->waves.size());
      for (size_t r = 0; r < wr->waves.size(); r++) winfo(o, wr->waves[r]);
      // --- k12: GlideComputerAirData-Zustand
      k1_d(o, calc->sink_rate); k1_d(o, calc->average); k1_d(o, calc->netto_average); k1_d(o, calc->gr);
      k1_d(o, calc->cruise_gr); k1_d(o, calc->average_gr); k1_d(o, calc->ld_vario);
      climb(o, calc->current_thermal); climb(o, calc->last_thermal); k1_d(o, calc->last_thermal_average_smooth);
      k1_i(o, calc->terrain_valid); k1_d(o, calc->terrain_altitude); k1_i(o, calc->altitude_agl_valid); k1_d(o, calc->altitude_agl);
      k1_d(o, calc->pressure.GetPascal()); k1_val(o, calc->pressure_available);
      { uint64_t hh = 0; for (unsigned r = 0; r < calc->climb_history.SIZE; r++) { hh = k1_mix(hh, calc->climb_history.vario[r]); hh = k1_mix(hh, (double)calc->climb_history.count[r]); }
        k1_i(o, (long long)(hh >> 1)); }
      sv(o, calc->estimated_wind); k1_val(o, calc->estimated_wind_available);
      sv(o, calc->wind); k1_val(o, calc->wind_available); k1_i(o, (long long)calc->wind_source);
      k1_d(o, calc->head_wind); k1_val(o, calc->head_wind_available);
      k1_ang(o, calc->sun_azimuth); k1_val(o, calc->sun_data_available);
      k1_d(o, calc->next_leg_eq_thermal);
      k1_val(o, calc->trace_history.circling_available);
      k1_i(o, calc->thermal_locator.sources.size());
      for (size_t r = 0; r < calc->thermal_locator.sources.size(); r++) { auto &src = calc->thermal_locator.sources[r];
        k1_d(o, src.lift_rate); k1_loc(o, src.location); k1_d(o, src.ground_height); k1_ts(o, src.time); }
      k1_i(o, ad->auto_qnh.countdown_autoqnh);
      k1_ts(o, ad->delta_time.last_time);
      auto &gr = ad->gr_computer;
      k1_i(o, gr.gr_calculator_initialised); k1_loc(o, gr.last_location); k1_d(o, gr.last_altitude); k1_val(o, gr.last_location_available);
      { auto &gc = gr.gr_calculator; k1_i(o, gc.totaldistance); k1_i(o, gc.start); k1_i(o, gc.size); k1_i(o, gc.valid); }

      // --- k13: GlideComputer-Zustand
      if (getenv("K13POS")) fprintf(stderr, "idle_due@%zu\n", (size_t)std::count(o.begin(), o.end(), ' '));
      k1_i(o, idle_due);
      k1_i(o, (long long)k11_events.size()); for (auto c : k11_events) k1_i(o, c); k11_events.clear();
      { auto &d = calc->date_time_local; k1_i(o, d.year); k1_i(o, d.month); k1_i(o, d.day); k1_i(o, d.hour); k1_i(o, d.minute); k1_i(o, d.second); }
      { auto &cs = calc->common_stats; k1_d(o, cs.height_min_working); k1_d(o, cs.height_max_working); k1_d(o, cs.height_fraction_working);
        k1_d(o, cs.vario_scale_positive); k1_d(o, cs.vario_scale_negative); }
      k1_i(o, calc->teammate_available); k1_i(o, calc->flarm_teammate_code_current);
      { bool def = calc->own_teammate_code.IsDefined(); k1_i(o, def);  // undefiniert: GetBearing/GetRange lesen im Original unbelegten Puffer (StaticString<10>)
        k1_ang(o, def ? calc->own_teammate_code.GetBearing() : Angle::Zero()); k1_d(o, def ? calc->own_teammate_code.GetRange() : 0.0); }
      k1_i(o, calc->flarm_teammate_code.IsDefined());
      if (calc->teammate_available) { k1_d(o, calc->teammate_vector.distance); k1_ang(o, calc->teammate_vector.bearing); gp(o, calc->teammate_location); }
      else { k1_d(o, 0.0); k1_ang(o, Angle::Zero()); gp(o, GeoPoint(Angle::Zero(), Angle::Zero())); }  // im Original unbelegt (Derived.cpp:22 setzt nur teammate_available)
      k1_i(o, calc->terrain_base_valid); k1_d(o, calc->terrain_base); gp(o, calc->terrain_warning_location);
      k1_d(o, calc->V_stf); k1_d(o, calc->auto_zoom_distance); k1_i(o, (long long)calc->planned_route.size());
      for (auto &rp : calc->planned_route) { gp(o, rp); k1_d(o, rp.altitude); }
      for (auto *ts : {&calc->task_stats, &calc->ordered_task_stats}) {
        k1_i(o, ts->task_valid); k1_i(o, ts->has_targets); k1_i(o, ts->inside_oz); k1_i(o, ts->need_to_arm); k1_i(o, ts->task_finished); k1_i(o, ts->flight_mode_final_glide);
        k1_d(o, ts->total.remaining.GetDistance()); k1_d(o, ts->current_leg.vector_remaining.distance);
        k1_d(o, ts->current_leg.vector_remaining.bearing.Native());
        k1_i(o, ts->current_leg.solution_remaining.IsOk());
        k1_d(o, ts->current_leg.solution_remaining.IsOk() ? ts->current_leg.solution_remaining.altitude_difference : 0.0);  // GlideResult::Reset (GlideResult.hpp:284) setzt nur validity
      }
      hist(o, calc->trace_history.BruttoVario);
      { auto &fd = gc.Finish_Derived_Info; k1_i(o, fd.flight.flying); k1_i(o, fd.ordered_task_stats.task_finished);
        k1_d(o, fd.common_stats.height_min_working); k1_d(o, fd.time_circling.count()); }
      k1_i(o, gc.team_code_ref_id); k1_i(o, gc.team_code_ref_found); gp(o, gc.team_code_ref_location);
      k1_i(o, gc.idle_clock.IsDefined());
      k1_d(o, (double)gc.trace_history_time.last_time.ToDuration().count());
      for (unsigned r = 0; r < ContestStatistics::N; r++) { k1_d(o, calc->contest_stats.result[r].score); k1_d(o, calc->contest_stats.result[r].distance);
        k1_d(o, calc->contest_stats.result[r].time.count()); k1_i(o, calc->contest_stats.solution[r].size()); }
      k1_d(o, calc->auto_mac_cready); k1_val(o, calc->auto_mac_cready_available);
      if (!getenv("K1FULL")) { uint64_t hv = 1469598103934665603ULL; for (unsigned char ch : o) hv = (hv ^ ch) * 1099511628211ULL;
        char b[40]; snprintf(b, sizeof b, ";%016llx", (unsigned long long)hv); o = b; }
      o = o0 + o;
    }
    std::cout << o << "\n";
  }
}
