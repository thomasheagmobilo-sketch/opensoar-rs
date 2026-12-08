// Referenz-Treiber (Welle k23b, Modul k23_task): InfoBoxes/Content/Task.cpp direkt aus dem Original. Aktiver Wegpunkt und Start-Zeitgrenzen
// kommen wie im Original aus einem echten ProtectedTaskManager/TaskManager (DoGoto, SetOrderedTaskSettings).
#include "k23_common.hpp"
#include "Widget/Widget.hpp"
#include "InfoBoxes/Content/Factory.hpp"
#include "InfoBoxes/Panel/Panel.hpp"
#include "BackendComponents.hpp"
#include "DataComponents.hpp"
#include "Engine/Task/TaskManager.hpp"
#include "Engine/Task/TaskBehaviour.hpp"
#include "Engine/Task/Ordered/Settings.hpp"
#include "Engine/Waypoint/Waypoints.hpp"
#include "Engine/Waypoint/Waypoint.hpp"
#include "Task/ProtectedTaskManager.hpp"
#include "Task/ProtectedTaskManager.cpp"
#include "Task/ProtectedRoutePlanner.cpp"
#include "Task/RoutePlannerGlue.cpp"
#include "Widget/Widget.cpp"
#include "Widget/CallbackWidget.cpp"
#include "InfoBoxes/Content/Task.cpp"
const InfoBoxPanel infobox_panel[] = {{nullptr, nullptr}};
#include "InfoBoxes/Content/Base.cpp"
const char *InfoBoxFactory::GetCaption(InfoBoxFactory::Type) noexcept { return ""; }
BackendComponents *backend_components;
DataComponents *data_components;

static uint64_t ex_wp_has, ex_khz, ex_maxh, ex_nm[4], ex_cm[4];
static double ex_lat, ex_lon;
static bool ex_show95;

static void glide(GlideResult &g, const std::string &k, uint64_t v, bool &ok) {
  if (k == "val") g.validity = v == 0 ? GlideResult::Validity::OK : v == 1 ? GlideResult::Validity::WIND_EXCESSIVE : v == 2 ? GlideResult::Validity::MACCREADY_INSUFFICIENT : GlideResult::Validity::NO_SOLUTION;
  else if (k == "ad") g.altitude_difference = K23D(v);
  else if (k == "pad") g.pure_glide_altitude_difference = K23D(v);
  else if (k == "pmin") g.pure_glide_min_arrival_altitude = K23D(v);
  else if (k == "ph") g.pure_glide_height = K23D(v);
  else if (k == "hc") g.height_climb = K23D(v);
  else if (k == "te") g.time_elapsed = FloatDuration(K23D(v));
  else ok = false;
}

static bool stats(TaskStats &s, const std::string &k, uint64_t v) {
  auto dot = k.find('.');
  if (dot != std::string::npos) {
    std::string e = k.substr(0, dot), rest = k.substr(dot + 1);
    ElementStat *el = e == "cl" ? &s.current_leg : e == "tot" ? &s.total : nullptr;
    if (!el) return false;
    auto dot2 = rest.find('.');
    if (dot2 != std::string::npos) {
      std::string g = rest.substr(0, dot2), gk = rest.substr(dot2 + 1);
      bool ok = true;
      if (g == "sr") glide(el->solution_remaining, gk, v, ok);
      else if (g == "s0") glide(el->solution_mc0, gk, v, ok);
      else ok = false;
      return ok;
    }
    if (rest == "vrd") el->vector_remaining.distance = K23D(v);
    else if (rest == "vrb") el->vector_remaining.bearing = Angle::Degrees(K23D(v));
    else if (rest == "trn") el->time_remaining_now = FloatDuration(K23D(v));
    else if (rest == "trs") el->time_remaining_start = FloatDuration(K23D(v));
    else if (rest == "grad") el->gradient = K23D(v);
    else if (rest == "remd") el->remaining.distance = K23D(v);
    else if (rest == "effd") el->remaining_effective.distance = K23D(v);
    else if (rest == "effs") el->remaining_effective.speed = K23D(v);
    else if (rest == "trvd") el->travelled.distance = K23D(v);
    else if (rest == "trvs") el->travelled.speed = K23D(v);
    else if (rest == "pld") el->planned.distance = K23D(v);
    else if (rest == "pls") el->planned.speed = K23D(v);
    else return false;
    return true;
  }
  if (k == "valid") s.task_valid = v != 0;
  else if (k == "inside") s.inside_oz = v != 0;
  else if (k == "finished") s.task_finished = v != 0;
  else if (k == "targets") s.has_targets = v != 0;
  else if (k == "dmax") s.distance_max = K23D(v);
  else if (k == "dmin") s.distance_min = K23D(v);
  else if (k == "dmaxt") s.distance_max_total = K23D(v);
  else if (k == "ifast") s.inst_speed_fast = K23D(v);
  else if (k == "islow") s.inst_speed_slow = K23D(v);
  else if (k == "ceff") s.cruise_efficiency = K23D(v);
  else if (k == "emc") s.effective_mc = K23D(v);
  else if (k == "start") s.start.time = TimeStamp{FloatDuration(K23D(v))};
  else if (k == "hdur") s.last_hour.duration = FloatDuration(K23D(v));
  else if (k == "hspeed") s.last_hour.speed = K23D(v);
  else return false;
  return true;
}

bool k23_apply(const std::string &k, uint64_t v) {
  auto &b = *k23_basic; auto &c = *k23_calculated; auto &s = *k23_settings; auto &cs = c.common_stats;
  if (k.compare(0, 2, "t.") == 0) return stats(c.task_stats, k.substr(2), v);
  if (k.compare(0, 2, "o.") == 0) return stats(c.ordered_task_stats, k.substr(2), v);
  if (k == "track") b.track = Angle::Degrees(K23D(v));
  else if (k == "track_av") K23V(b.track_available, v);
  else if (k == "lat") b.location.latitude = Angle::Degrees(K23D(v));
  else if (k == "lon") b.location.longitude = Angle::Degrees(K23D(v));
  else if (k == "loc_av") K23V(b.location_available, v);
  else if (k == "baro_av") K23V(b.baro_altitude_available, v);
  else if (k == "gps_av") K23V(b.gps_altitude_available, v);
  else if (k == "nav") b.nav_altitude = K23D(v);
  else if (k == "gs") b.ground_speed = K23D(v);
  else if (k == "gs_av") K23V(b.ground_speed_available, v);
  else if (k == "time") b.time = TimeStamp{FloatDuration(K23D(v))};
  else if (k == "time_av") K23V(b.time_available, v);
  else if (k == "dtl_h") c.date_time_local.hour = (uint8_t)v;
  else if (k == "dtl_m") c.date_time_local.minute = (uint8_t)v;
  else if (k == "dtl_s") c.date_time_local.second = (uint8_t)v;
  else if (k == "aat_rem") cs.aat_time_remaining = FloatDuration(K23D(v));
  else if (k == "aat_tgt") cs.aat_speed_target = K23D(v);
  else if (k == "aat_max") cs.aat_speed_max = K23D(v);
  else if (k == "aat_min") cs.aat_speed_min = K23D(v);
  else if (k == "tu") cs.TimeUnderStartMaxHeight = TimeStamp{FloatDuration(K23D(v))};
  else if (k == "open_s") cs.start_open_time_span.start.value = std::chrono::duration<uint16_t, std::chrono::minutes::period>((uint16_t)v);
  else if (k == "open_e") cs.start_open_time_span.end.value = std::chrono::duration<uint16_t, std::chrono::minutes::period>((uint16_t)v);
  else if (k == "pev_start") cs.pev_start = (time_t)v;
  else if (k == "pev_open") cs.pev_open = (time_t)v;
  else if (k == "pev_closed") cs.pev_closed = (time_t)v;
  else if (k == "osum_active") cs.ordered_summary.active = (unsigned)v;
  else if (k == "drift") s.task.glide.predict_wind_drift = v != 0;
  else if (k == "wp_has") ex_wp_has = v;
  else if (k == "wp_lat") ex_lat = K23D(v);
  else if (k == "wp_lon") ex_lon = K23D(v);
  else if (k.size() == 3 && k.compare(0, 2, "nm") == 0) ex_nm[k[2] - '0'] = v;
  else if (k.size() == 3 && k.compare(0, 2, "cm") == 0) ex_cm[k[2] - '0'] = v;
  else if (k == "khz") ex_khz = v;
  else if (k == "now") k23_now = (time_t)v;
  else if (k == "show95") ex_show95 = v != 0;
  else if (k == "maxh") ex_maxh = v;
  else return false;
  return true;
}

static std::string k23_text(const uint64_t *p) {
  std::string t;
  for (int i = 0; i < 4; i++) for (int j = 0; j < 8; j++) t.push_back((char)((p[i] >> (8 * j)) & 0xff));
  while (!t.empty() && t.back() == 0) t.pop_back();
  return t;
}

bool k23_run(const std::string &f, InfoBoxData &d) {
  k23_map->show_95_percent_rule_helpers = ex_show95;
  TaskBehaviour tb; tb.SetDefaults();
  Waypoints wps;
  auto *tm = new TaskManager(tb, wps);
  OrderedTaskSettings ots; ots.SetDefaults();
  ots.start_constraints.max_height = (unsigned)ex_maxh;
  tm->SetOrderedTaskSettings(ots);
  if (ex_wp_has) {
    Waypoint w(GeoPoint(Angle::Degrees(ex_lon), Angle::Degrees(ex_lat)));
    w.name = k23_text(ex_nm); w.comment = k23_text(ex_cm);
    w.radio_frequency = RadioFrequency::FromKiloHertz((unsigned)ex_khz);
    tm->DoGoto(std::make_shared<Waypoint>(std::move(w)));
  }
  auto *ptm = new ProtectedTaskManager(*tm, tb);
  static BackendComponents bc; bc.protected_task_manager = ptm; backend_components = &bc;
  bool ok = true;
  if (f == "bearing") UpdateInfoBoxBearing(d);
  else if (f == "bdiff") UpdateInfoBoxBearingDiff(d);
  else if (f == "radial") UpdateInfoBoxRadial(d);
  else if (f == "nextwp") InfoBoxContentNextWaypoint().Update(d);
  else if (f == "ndist") UpdateInfoBoxNextDistance(d);
  else if (f == "ndistnom") UpdateInfoBoxNextDistanceNominal(d);
  else if (f == "nete") UpdateInfoBoxNextETE(d);
  else if (f == "neta") UpdateInfoBoxNextETA(d);
  else if (f == "nalt") UpdateInfoBoxNextAltitudeDiff(d);
  else if (f == "nalt0") UpdateInfoBoxNextMC0AltitudeDiff(d);
  else if (f == "nreq") UpdateInfoBoxNextAltitudeRequire(d);
  else if (f == "narr") UpdateInfoBoxNextAltitudeArrival(d);
  else if (f == "ngr") UpdateInfoBoxNextGR(d);
  else if (f == "fdist") UpdateInfoBoxFinalDistance(d);
  else if (f == "fete") UpdateInfoBoxFinalETE(d);
  else if (f == "feta") UpdateInfoBoxFinalETA(d);
  else if (f == "falt") UpdateInfoBoxFinalAltitudeDiff(d);
  else if (f == "falt0") UpdateInfoBoxFinalMC0AltitudeDiff(d);
  else if (f == "freq") UpdateInfoBoxFinalAltitudeRequire(d);
  else if (f == "tspd") UpdateInfoBoxTaskSpeed(d);
  else if (f == "tspda") UpdateInfoBoxTaskSpeedAchieved(d);
  else if (f == "tspdi") UpdateInfoBoxTaskSpeedInstant(d);
  else if (f == "tspdh") UpdateInfoBoxTaskSpeedHour(d);
  else if (f == "tspde") UpdateInfoBoxTaskSpeedEst(d);
  else if (f == "fgr") UpdateInfoBoxFinalGR(d);
  else if (f == "aatt") UpdateInfoBoxTaskAATime(d);
  else if (f == "aatdt") UpdateInfoBoxTaskAATimeDelta(d);
  else if (f == "aatd") UpdateInfoBoxTaskAADistance(d);
  else if (f == "aatdmax") UpdateInfoBoxTaskAADistanceMax(d);
  else if (f == "aatdmin") UpdateInfoBoxTaskAADistanceMin(d);
  else if (f == "aats") UpdateInfoBoxTaskAASpeed(d);
  else if (f == "aatsmax") UpdateInfoBoxTaskAASpeedMax(d);
  else if (f == "aatsmin") UpdateInfoBoxTaskAASpeedMin(d);
  else if (f == "tumh") UpdateInfoBoxTaskTimeUnderMaxHeight(d);
  else if (f == "nevmg") UpdateInfoBoxNextETEVMG(d);
  else if (f == "navmg") UpdateInfoBoxNextETAVMG(d);
  else if (f == "fevmg") UpdateInfoBoxFinalETEVMG(d);
  else if (f == "ceff") UpdateInfoBoxCruiseEfficiency(d);
  else if (f == "sopen") UpdateInfoBoxStartOpen(d);
  else if (f == "sopena") UpdateInfoBoxStartOpenArrival(d);
  else if (f == "narrow") InfoBoxContentNextArrow().Update(d);
  else if (f == "etaaat") UpdateInfoTaskETAorAATdT(d);
  else ok = false;
  ex_wp_has = ex_khz = ex_maxh = 0; ex_lat = ex_lon = 0; ex_show95 = false;
  std::memset(ex_nm, 0, sizeof ex_nm); std::memset(ex_cm, 0, sizeof ex_cm);
  return ok;
}
#include "k23_main.hpp"
