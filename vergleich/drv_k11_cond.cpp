// Treiber k11_cond: ORIGINAL ConditionMonitors (Wind/FinalGlide/Sunset/AATTime/GlideTerrain/LandableReachable)
// und Fall "luft": WarningComputer + AirspaceWarningManager + AirspaceEnterMonitor.
// Fall "mon": mon n Schritte; Schritt: time clock bits alt_diff time_elapsed validity height_climb wind_bearing wind_norm lat lon
//   year month day hour minute second utc_offset_min time_remaining_now aat_time_remaining
//   bits: 0 flying 1 task_valid 2 wind_available 3 location_available 4 time_available 5 gps_real 6 terrain_warning
//         7 task_type_ordered 8 ordered_task_valid 9 has_targets 10 started 11 active_has_next 12 task_finished 13 landable_reachable
#include "k11_common.hpp"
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
#include "Engine/Airspace/Airspaces.hpp"
#include "Engine/Airspace/AirspaceCircle.hpp"
#include "Geo/SpeedVector.hpp"
#include "time/RoughTime.hpp"

static void mon_case(std::istringstream &in, std::string &o) {
  unsigned n; in >> n;
  auto *mons = mk<ConditionMonitors>();
  auto *basic = mk<NMEAInfo>(); basic->Reset();
  auto *calc = mk<DerivedInfo>(); calc->Reset();
  auto *cs = mk<ComputerSettings>();
  for (unsigned s = 0; s < n; s++) {
    std::string t[20]; unsigned bits; int val, yy, mo, dd, hh, mi, ss, utc;
    in >> t[0] >> t[1] >> bits >> t[2] >> t[3] >> val >> t[4] >> t[5] >> t[6] >> t[7] >> t[8] >> yy >> mo >> dd >> hh >> mi >> ss >> utc >> t[9] >> t[10];
    basic->clock = TimeStamp(FloatDuration(k1_h2d(t[1])));
    basic->time = TimeStamp(FloatDuration(k1_h2d(t[0])));
    if ((bits >> 4) & 1) basic->time_available.Update(basic->clock); else basic->time_available.Clear();
    basic->location = k1_geo(k1_h2d(t[7]), k1_h2d(t[8]));
    if ((bits >> 3) & 1) basic->location_available.Update(basic->clock); else basic->location_available.Clear();
    basic->date_time_utc = BrokenDateTime(yy, mo, dd, hh, mi, ss);
    basic->gps.real = (bits >> 5) & 1;
    calc->flight.flying = bits & 1;
    calc->task_stats.task_valid = (bits >> 1) & 1;
    auto &res = calc->task_stats.total.solution_remaining;
    res.altitude_difference = k1_h2d(t[2]);
    res.time_elapsed = FloatDuration(k1_h2d(t[3]));
    res.validity = (GlideResult::Validity)val;
    res.height_climb = k1_h2d(t[4]);
    calc->wind = SpeedVector(Angle::Degrees(k1_h2d(t[5])), k1_h2d(t[6]));
    if ((bits >> 2) & 1) calc->wind_available.Update(basic->clock); else calc->wind_available.Clear();
    calc->terrain_warning_location = ((bits >> 6) & 1) ? k1_geo(10.0, 20.0) : GeoPoint::Invalid();
    calc->common_stats.task_type = ((bits >> 7) & 1) ? TaskType::ORDERED : TaskType::NONE;
    calc->ordered_task_stats.task_valid = (bits >> 8) & 1;
    calc->ordered_task_stats.has_targets = (bits >> 9) & 1;
    calc->ordered_task_stats.start.time = ((bits >> 10) & 1) ? TimeStamp(FloatDuration(1.0)) : TimeStamp::Undefined();
    calc->common_stats.active_has_next = (bits >> 11) & 1;
    calc->ordered_task_stats.task_finished = (bits >> 12) & 1;
    calc->common_stats.landable_reachable = (bits >> 13) & 1;
    calc->ordered_task_stats.total.time_remaining_now = FloatDuration(k1_h2d(t[9]));
    calc->common_stats.aat_time_remaining = FloatDuration(k1_h2d(t[10]));
    cs->utc_offset = RoughTimeDelta::FromMinutes(utc);
    mons->Update(*basic, *calc, *cs);
    o += ";"; k11_flush(o);
    k1_d(o, mons->finalglide.tad); k1_d(o, mons->finalglide.last_tad); k1_d(o, mons->finalglide.Interval_Notification.count());
    k1_d(o, mons->wind.last_wind.norm); k1_ang(o, mons->wind.last_wind.bearing); k1_i(o, mons->landablereachable.last_reachable);
    k1_ts(o, mons->wind.LastTime_Notification); k1_ts(o, mons->wind.LastTime_Check);
    k1_ts(o, mons->finalglide.LastTime_Notification); k1_ts(o, mons->sunset.LastTime_Notification); k1_ts(o, mons->aattime.LastTime_Notification);
  }
}


// Fall "luft": luft nas {id lon lat r ref_b alt_b fl_b ref_t alt_t fl_t cls days} warn_time ack_time margin enable mc nsteps
//   Schritt: time clock lat lon navalt qnh_hPa bits dow gs track ack_id
//   bits: 0 time_available 1 location_available 2 nav_altitude_available 3 circling 4 flying 5 neuer WarningComputer(Reset) 6 ack(ack_id) 7 acka 8 ackd(ack_id) 9 terrain_valid (altitude_agl = nav_altitude - 150)
static void luft_case(std::istringstream &in, std::string &o) {
  unsigned nas; in >> nas;
  auto *as = new Airspaces();
  std::vector<AirspacePtr> pool;
  for (unsigned k = 0; k < nas; k++) {
    std::string lon, lat, r, ab, fb, at, ft; int rb, rt, cls, days; int id;
    in >> id >> lon >> lat >> r >> rb >> ab >> fb >> rt >> at >> ft >> cls >> days;
    auto p = std::make_shared<AirspaceCircle>(GeoPoint(Angle::Native(k1_h2d(lon)), Angle::Native(k1_h2d(lat))), k1_h2d(r));
    AirspaceAltitude b, t;
    b.reference = (AltitudeReference)rb; b.altitude = k1_h2d(ab); b.flight_level = k1_h2d(fb); b.altitude_above_terrain = 0;
    t.reference = (AltitudeReference)rt; t.altitude = k1_h2d(at); t.flight_level = k1_h2d(ft); t.altitude_above_terrain = 0;
    p->SetProperties("a", (AirspaceClass)cls, (AirspaceClass)cls, b, t);
    AirspaceActivity act; if (days == 100) act.SetWeekdays(); else if (days == 101) act.SetWeekend(); else act = AirspaceActivity((int8_t)days);
    p->SetDays(act);
    as->Add(p);
    pool.push_back(p);
  }
  as->Optimise();
  unsigned wt, at_, margin; int enable; std::string mc, mcs; unsigned n;
  in >> wt >> at_ >> margin >> enable >> mc >> n;
  auto *cs = mk<ComputerSettings>();
  cs->airspace.enable_warnings = enable;
  cs->airspace.warnings.warning_time = std::chrono::duration<unsigned>(wt);
  cs->airspace.warnings.acknowledgement_time = std::chrono::duration<unsigned>(at_);
  cs->airspace.warnings.altitude_warning_margin = margin;
  for (unsigned k = 0; k < AIRSPACECLASSCOUNT; k++) cs->airspace.warnings.class_warnings[k] = true;
  cs->polar.glide_polar_task = GlidePolar(0, 1.0, 0.0);
  cs->polar.glide_polar_task.SetMC(k1_h2d(mc));
  auto *basic = mk<MoreData>(); basic->Reset();
  auto *calc = mk<DerivedInfo>(); calc->Reset();
  auto *wi = mk<AirspaceWarningsInfo>();
  void *wmem = ::operator new(sizeof(WarningComputer)); std::memset(wmem, 0, sizeof(WarningComputer));   // initialised bleibt im Original unbelegt: definiert nullen
  auto *wc = new (wmem) WarningComputer(cs->airspace.warnings, *as);
  wc->Reset();   // delta_time/initialised sind nach dem Konstruktor unbelegt; der Besitzer ruft Reset() vor der Nutzung (Rust: new() setzt denselben Zustand)
  auto *mm = new MoreConditionMonitors(wc->GetManager());
  for (unsigned s = 0; s < n; s++) {
    std::string t0, t1, la, lo, na, qn, gs, tr; unsigned bits; int dow, ackid;
    in >> t0 >> t1 >> la >> lo >> na >> qn >> bits >> dow >> gs >> tr >> ackid;
    basic->time = TimeStamp(FloatDuration(k1_h2d(t0)));
    basic->clock = TimeStamp(FloatDuration(k1_h2d(t1)));
    if (bits & 1) basic->time_available.Update(basic->clock); else basic->time_available.Clear();
    basic->location = k1_geo(k1_h2d(la), k1_h2d(lo));
    if (bits & 2) basic->location_available.Update(basic->clock); else basic->location_available.Clear();
    basic->nav_altitude = k1_h2d(na);
    if (bits & 4) basic->gps_altitude_available.Update(basic->clock); else basic->gps_altitude_available.Clear();
    basic->ground_speed = k1_h2d(gs);
    basic->track = Angle::Native(k1_h2d(tr));
    cs->pressure = AtmosphericPressure::HectoPascal(k1_h2d(qn));
    calc->date_time_local.day_of_week = dow;
    calc->circling = (bits >> 3) & 1;
    calc->flight.flying = (bits >> 4) & 1;
    calc->terrain_valid = (bits >> 9) & 1; calc->altitude_agl = basic->nav_altitude - 150.0;
    basic->acceleration.available = (bits >> 10) & 1; basic->acceleration.g_load = 1.5;
    if ((bits >> 5) & 1) wc->Reset();
    if (ackid >= 0 && ackid < (int)pool.size()) {
      if ((bits >> 6) & 1) wc->GetManager().Acknowledge(pool[ackid]);
      if ((bits >> 8) & 1) wc->GetManager().AcknowledgeDay(pool[ackid], true);
    }
    if ((bits >> 7) & 1) wc->GetManager().AcknowledgeAll();
    wc->Update(*cs, *basic, *calc, *wi);
    mm->Update(*basic, *calc, *cs);
    o += ";"; k11_flush(o);
    {
      ProtectedAirspaceWarningManager::Lease lease(wc->GetManager());
      k1_i(o, (long long)lease->GetSerial().value);
      k1_i(o, lease->empty()); k1_i(o, (long long)lease->size());
      for (auto it = lease->begin(); it != lease->end(); ++it) { const auto &w = *it; for (size_t q = 0; q < pool.size(); q++) if (&w.GetAirspace() == pool[q].get()) k1_i(o, (long long)q); k1_i(o, (int)w.GetWarningState()); k1_i(o, w.IsInside()); k1_i(o, w.IsActive()); }
    }
    k1_val(o, wi->latest);
  }
}

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream in(line);
    std::string typ; in >> typ; std::string o;
    if (typ == "mon") mon_case(in, o);
    else if (typ == "luft") luft_case(in, o);
    std::cout << o << "\n";
  }
}
