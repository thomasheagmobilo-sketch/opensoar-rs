// Treiber k1_flug: ruft das ORIGINAL-C++ (FlyingComputer, CirclingComputer, ThermalLocator,
// ThermalBandComputer, LiftDatabaseComputer, WaveComputer) zustandsbehaftet auf.
// Gebaut mit -fno-access-control (private Member werden mit ausgegeben) und ohne Release-Asserts (wie Android).
// Kopf: TYP takeoff_speed(hex) wave_enabled cruise_thr(hex) circ_thr(hex) nsteps ; Schritt-Format siehe k1_common.hpp
//   e: 0 altitude_agl 1 gps_vario 2 energy_height 3 noise_level 4 flight_mode(0/1/2) 5 wind_bearing 6 wind_norm
//   f2: 0 agl_valid 1 noise_available 2 replay 3 ext_trigger_enabled 4 Reset aller Rechner 5 Wave-Schalter umkehren
#include "k1_common.hpp"
#include "Computer/FlyingComputer.hpp"
#include "Computer/CirclingComputer.hpp"
#include "Computer/ThermalLocator.hpp"
#include "Computer/ThermalBandComputer.hpp"
#include "Computer/LiftDatabaseComputer.hpp"
#include "Computer/WaveComputer.hpp"
#include "Computer/Settings.hpp"
#include "NMEA/ThermalLocator.hpp"
#include "Geo/SpeedVector.hpp"
#include "Terrain/RasterTerrain.hpp"   // Attrappe aus ref/k1_terrain_stub (siehe bau_drv.sh)
#include "Geo/Math.hpp"
#include "NMEA/Derived.hpp"
#include "NMEA/ClimbInfo.hpp"
#include "NMEA/ClimbHistory.hpp"
#include "NMEA/FlyingState.hpp"
#include "TeamCode/TeamCode.hpp"
#include "Computer/ThermalRecency.hpp"
#include "Engine/Navigation/Aircraft.hpp"
#include <cmath>
// Original-Quelle ThermalBase.cpp, Funktion umbenannt (die Bibliotheksfassung haengt am echten RasterTerrain)
#define EstimateThermalBase EstimateThermalBaseK1
#include "Computer/ThermalBase.cpp"
#undef EstimateThermalBase

template <class T> static T *mk() {
  void *p = ::operator new(sizeof(T)); std::memset(p, 0, sizeof(T)); return new (p) T();
}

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

// ---- Testkarte fuer ThermalBase: Zellen 1/400 rad, Hoehe aus Hash(seed, Zelle); 10 % ungueltig (-32768), 5 % Wasser (-30001), Rest 0..3499
static uint64_t g_seed = 0;
static uint64_t smix(uint64_t z) {
  z += 0x9E3779B97F4A7C15ULL; z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9ULL; z = (z ^ (z >> 27)) * 0x94D049BB133111EBULL; return z ^ (z >> 31);
}
TerrainHeight RasterMap::GetHeight(const GeoPoint &p) const noexcept {
  long long ix = (long long)std::floor(p.longitude.Native() * 400.0), iy = (long long)std::floor(p.latitude.Native() * 400.0);
  uint64_t h = smix(g_seed ^ ((uint64_t)ix * 0x9E3779B1ULL) ^ ((uint64_t)iy << 32) ^ ((uint64_t)iy * 0x85EBCA6BULL));
  unsigned r = h % 100;
  if (r < 10) return TerrainHeight::Invalid();
  if (r < 15) return TerrainHeight(-30001);
  return TerrainHeight((int16_t)((h >> 20) % 3500));
}

// Fall-Typ "tbase": tbase n ; je Fall: seed terrain(0/1) lat_deg lon_deg alt avg wind_bearing_deg wind_norm
static void tbase_case(std::istringstream &in, std::string &o) {
  unsigned n; in >> n;
  RasterTerrain terr;
  for (unsigned s = 0; s < n; s++) {
    unsigned long long seed; unsigned has; std::string la, lo, al, av, wb, wn;
    in >> seed >> has >> la >> lo >> al >> av >> wb >> wn;
    g_seed = seed;
    GeoPoint gl; double ga = -1;
    EstimateThermalBaseK1(has ? &terr : nullptr, k1_geo(k1_h2d(la), k1_h2d(lo)), k1_h2d(al), k1_h2d(av),
                          SpeedVector(Angle::Degrees(k1_h2d(wb)), k1_h2d(wn)), gl, ga);
    o += ";"; k1_loc(o, gl); k1_d(o, ga);
  }
}

// Fall-Typ "fstate": fstate tos n ; Ops: S time lat lon alt gs dt (FlyingComputer::Compute(AircraftState)) | F time (Finish) | X (Reset)
static void fstate_case(std::istringstream &in, std::string &o) {
  std::string tos; unsigned n; in >> tos >> n;
  double takeoff_speed = k1_h2d(tos);
  auto *fc = mk<FlyingComputer>(); fc->Reset();
  FlyingState fl; std::memset(&fl, 0, sizeof fl); fl.Reset();
  for (unsigned s = 0; s < n; s++) {
    std::string op, a, b, c, d, e, f; in >> op;
    if (op == "S") {
      in >> a >> b >> c >> d >> e >> f;
      AircraftState st; std::memset(&st, 0, sizeof st);
      st.time = TimeStamp(FloatDuration(k1_h2d(a))); st.location = k1_geo(k1_h2d(b), k1_h2d(c));
      st.altitude = k1_h2d(d); st.ground_speed = k1_h2d(e);
      fc->Compute(takeoff_speed, st, FloatDuration(k1_h2d(f)), fl);
    } else if (op == "F") {
      in >> a; fc->Finish(fl, TimeStamp(FloatDuration(k1_h2d(a))));
    } else { fc->Reset(); fl.Reset(); }
    o += ";";
    k1_i(o, fl.flying); k1_i(o, fl.on_ground); k1_i(o, fl.powered); k1_d(o, fl.flight_time.count());
    k1_ts(o, fl.takeoff_time); gp(o, fl.takeoff_location); k1_d(o, fl.takeoff_altitude);
    k1_ts(o, fl.landing_time); gp(o, fl.landing_location);
    k1_d(o, fc->stationary_clock.value.count()); k1_d(o, fc->moving_clock.value.count()); k1_d(o, fc->climbing_clock.value.count());
    k1_ts(o, fc->moving_since); gp(o, fc->moving_at); k1_d(o, fc->moving_altitude);
    k1_ts(o, fc->stationary_since); gp(o, fc->stationary_at); k1_d(o, fc->last_ground_altitude);
  }
}


// Attrappen fuer Teile von ComputerSettings::SetDefaults, die nicht zu k1 gehoeren (Zeitzone, Teamcode-/Luftraum-Einstellungen)
#include "time/Zone.hxx"
#include "TeamCode/Settings.hpp"
#include "Airspace/AirspaceComputerSettings.hpp"
int GetTimeZoneOffset() noexcept { return 0; }
void TeamCodeSettings::SetDefaults() {}
void AirspaceComputerSettings::SetDefaults() {}

// ---- Fall-Typ "api": kleine Zugriffs-/Standardfunktionen aus Settings/State (k1c: Abdeckung settings.rs, state.rs, thermal_recency.rs)
static void api_case(std::istringstream &in, std::string &o) {
  std::string kind; in >> kind;
  auto rd = [&]() { std::string x; in >> x; return k1_h2d(x); };
  auto ts = [&](double x) { return TimeStamp(FloatDuration(x)); };
  if (kind == "set") {
    unsigned mode, tri; in >> mode >> tri;
    ComputerSettings cs; std::memset(&cs, 0, sizeof cs); cs.SetDefaults();
    k1_i(o, cs.wind.circling_wind); k1_i(o, cs.wind.zig_zag_wind); k1_i(o, cs.wind.external_wind); k1_i(o, cs.wind.manual_wind_available.IsValid());
    k1_d(o, cs.polar.degradation_factor); k1_d(o, cs.polar.bugs); k1_i(o, cs.polar.glide_polar_task.IsValid());
    k1_i(o, cs.polar.ballast_timer_active); k1_i(o, cs.polar.auto_bugs);
    k1_i(o, (int)cs.features.final_glide_terrain); k1_i(o, cs.features.block_stf_enabled); k1_i(o, cs.features.nav_baro_altitude_enabled);
    k1_i(o, cs.circling.external_trigger_cruise_enabled); k1_d(o, cs.circling.cruise_to_circling_mode_switch_threshold.count()); k1_d(o, cs.circling.circling_to_cruise_mode_switch_threshold.count());
    k1_i(o, cs.wave.enabled); k1_i(o, (int)cs.average_eff_time);
    k1_d(o, cs.forecast_temperature.ToKelvin()); k1_d(o, cs.pressure.GetPascal()); k1_i(o, cs.pressure_available.IsValid());
    k1_i(o, (int)cs.stf_switch.stf_mode); k1_d(o, cs.stf_switch.switch_threshold.count());
    cs.wind.SetLegacyAutoWindMode(mode);
    k1_i(o, cs.wind.GetLegacyAutoWindMode()); k1_i(o, cs.wind.IsAutoWindEnabled()); k1_i(o, cs.wind.CirclingWindEnabled()); k1_i(o, cs.wind.ZigZagWindEnabled());
    cs.stf_switch.Set((TriState)tri);
    k1_i(o, (int)cs.stf_switch.stf_mode); k1_d(o, cs.stf_switch.switch_threshold.count()); k1_i(o, cs.stf_switch.IsValid());
  } else if (kind == "climb") {
    OneClimbInfo oc; std::memset(&oc, 0, sizeof oc);
    oc.start_time = ts(rd()); oc.end_time = ts(rd()); oc.gain = rd();
    oc.CalculateAll();
    k1_i(o, oc.IsDefined()); k1_d(o, oc.duration.count()); k1_d(o, oc.lift_rate);
    ClimbHistory ch; std::memset(&ch, 0, sizeof ch); ch.Clear();
    unsigned n; in >> n;
    for (unsigned i = 0; i < n; i++) { unsigned sp, cnt; in >> sp; double v = rd(); in >> cnt; for (unsigned c = 0; c < cnt; c++) ch.Add(sp, v); }
    for (unsigned sp = 0; sp < 105; sp++) { bool c = ch.Check(sp); k1_i(o, c); if (c) k1_d(o, ch.Get(sp)); }
  } else if (kind == "tsrc") {
    unsigned n; in >> n;
    ThermalLocatorInfo tli; std::memset(&tli, 0, sizeof tli); tli.Clear();
    for (unsigned i = 0; i < n; i++) {
      double la = rd(), lo = rd(), gh = rd(), lr = rd(), t = rd();
      ThermalSource &src = tli.AllocateSource();
      src.location = k1_geo(la, lo); src.ground_height = gh; src.lift_rate = lr; src.time = ts(t);
    }
    double alt = rd(), wb = rd(), wn = rd();
    SpeedVector w(Angle::Degrees(wb), wn);
    k1_i(o, tli.sources.size());
    for (unsigned i = 0; i < tli.sources.size(); i++) {
      auto &sc = tli.sources[i];
      gp(o, sc.location); k1_d(o, sc.ground_height); k1_d(o, sc.lift_rate); k1_ts(o, sc.time);
      gp(o, sc.CalculateAdjustedLocation(alt, w));
    }
  } else if (kind == "der") {
    auto *di = mk<DerivedInfo>();
    unsigned tbv, wav, mav; in >> tbv;
    di->terrain_base_valid = tbv; di->terrain_altitude = rd(); di->terrain_base = rd();
    di->common_stats.height_max_working = rd();
    double h = rd(), safety = rd();
    in >> wav; double wb = rd(), wn = rd(), clock = rd();
    if (wav) di->wind_available.Update(ts(clock));
    di->wind = SpeedVector(Angle::Degrees(wb), wn);
    in >> mav; double mc_old = rd(), mc_new = rd();
    if (mav) { di->auto_mac_cready_available.Update(ts(clock)); }
    di->auto_mac_cready = mc_old;
    k1_d(o, di->GetTerrainBaseFallback());
    SpeedVector wz = di->GetWindOrZero(); k1_ang(o, wz.bearing); k1_d(o, wz.norm);
    k1_d(o, di->CalculateWorkingFraction(h, safety));
    di->ProvideAutoMacCready(ts(clock + 1.0), mc_new);
    k1_val(o, di->auto_mac_cready_available); k1_d(o, di->auto_mac_cready);
    double t0 = rd(), t1 = rd();
    di->estimated_wind_available.Update(ts(t0)); di->head_wind_available.Update(ts(t0)); di->auto_mac_cready_available.Update(ts(t0)); di->sun_data_available.Update(ts(t0));
    di->Expire(ts(t1));
    k1_val(o, di->estimated_wind_available); k1_val(o, di->head_wind_available); k1_val(o, di->auto_mac_cready_available); k1_val(o, di->sun_data_available); k1_val(o, di->wind_available);
  } else if (kind == "fl") {
    unsigned td, rdf, fly, pw, tcode; in >> td >> rdf >> fly >> pw >> tcode;
    FlyingState fs; std::memset(&fs, 0, sizeof fs);
    fs.takeoff_time = td ? ts(rd()) : TimeStamp::Undefined();
    fs.release_time = rdf ? ts(rd()) : TimeStamp::Undefined();
    fs.flying = fly; fs.powered = pw;
    k1_i(o, fs.HasTakenOff()); k1_i(o, fs.IsTowing()); k1_i(o, fs.IsGliding());
    TeamCode tc; std::memset(&tc, 0, sizeof tc);
    k1_i(o, tc.IsDefined());
    if (tcode) { tc.code.buffer()[0] = (char)tcode; }
    k1_i(o, tc.IsDefined()); tc.Clear(); k1_i(o, tc.IsDefined());
  } else if (kind == "trec") {
    unsigned n; in >> n;
    for (unsigned i = 0; i < n; i++) { unsigned x; in >> x; k1_d(o, thermal_recency_fn(x)); k1_d(o, thermal_fn((int)x)); }
  }
}

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream in(line);
    std::string typ; in >> typ;
    if (typ == "tbase") { std::string o; tbase_case(in, o); std::cout << o << "\n"; continue; }
    if (typ == "api") { std::string o; api_case(in, o); std::cout << o << "\n"; continue; }
    if (typ == "fstate") { std::string o; fstate_case(in, o); std::cout << o << "\n"; continue; }
    unsigned wave_en, n; std::string tos, cthr, rthr;
    in >> tos >> wave_en >> cthr >> rthr >> n;
    double takeoff_speed = k1_h2d(tos);
    CirclingSettings cs; std::memset(&cs, 0, sizeof cs); cs.SetDefaults();
    cs.cruise_to_circling_mode_switch_threshold = std::chrono::duration<double>(k1_h2d(cthr));
    cs.circling_to_cruise_mode_switch_threshold = std::chrono::duration<double>(k1_h2d(rthr));
    WaveSettings ws; std::memset(&ws, 0, sizeof ws); ws.enabled = wave_en;
    auto *fc = mk<FlyingComputer>(); fc->Reset();
    auto *cc = mk<CirclingComputer>(); cc->Reset();
    auto *tl = mk<ThermalLocator>(); tl->Reset();
    auto *tb = mk<ThermalBandComputer>(); tb->Reset();
    auto *ld = mk<LiftDatabaseComputer>();
    auto *wc = mk<WaveComputer>(); wc->Reset();
    auto *wr = mk<WaveResult>();
    auto *basic = mk<MoreData>(); basic->Reset();
    auto *calc = mk<DerivedInfo>(); calc->Reset();
    calc->flight.Reset();
    ld->Reset(calc->lift_database, calc->trace_history.CirclingAverage);

    std::string o;
    for (unsigned s = 0; s < n; s++) {
      K1Step st; if (!k1_read_step(in, st)) { o += " FEHLER"; break; }
      k1_apply(*basic, st);
      calc->altitude_agl = st.e[0]; calc->altitude_agl_valid = st.f2 & 1;
      basic->gps_vario = st.e[1];
      basic->energy_height = st.e[2];
      basic->engine_noise_level = (unsigned)st.e[3];
      if ((st.f2 >> 1) & 1) basic->engine_noise_level_available.Update(basic->clock); else basic->engine_noise_level_available.Clear();
      basic->gps.replay = (st.f2 >> 2) & 1;
      basic->switch_state.flight_mode = (SwitchState::FlightMode)(unsigned)st.e[4];
      cs.external_trigger_cruise_enabled = (st.f2 >> 3) & 1;
      if ((st.f2 >> 4) & 1) {
        fc->Reset(); calc->flight.Reset(); cc->Reset(); tl->Reset(); tb->Reset(); wc->Reset();
        ld->Reset(calc->lift_database, calc->trace_history.CirclingAverage);
      }
      if ((st.f2 >> 5) & 1) ws.enabled = !ws.enabled;

      fc->Compute(takeoff_speed, *basic, *calc, calc->flight);
      cc->TurnRate(*calc, *basic, calc->flight);
      cc->Turning(*calc, *basic, calc->flight, cs);
      cc->PercentCircling(*basic, calc->flight, *calc);
      cc->MaxHeightGain(*basic, calc->flight, *calc);
      tl->Process(calc->circling, basic->time, basic->location, basic->netto_vario,
                  SpeedVector(Angle::Degrees(st.e[5]), st.e[6]), calc->thermal_locator);
      tb->Compute(*basic, *calc, calc->thermal_encounter_band, calc->thermal_encounter_collection);
      ld->Compute(calc->lift_database, calc->trace_history.CirclingAverage, *basic, *calc);
      wc->Compute(*basic, calc->flight, *wr, ws);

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
      if (!getenv("K1FULL")) { uint64_t hv = 1469598103934665603ULL; for (unsigned char ch : o) hv = (hv ^ ch) * 1099511628211ULL;
        char b[40]; snprintf(b, sizeof b, ";%016llx", (unsigned long long)hv); o = b; }
      o = o0 + o;
    }
    std::cout << o << "\n";
  }
}
