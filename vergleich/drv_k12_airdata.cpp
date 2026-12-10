// Treiber k12_airdata: ORIGINAL GlideComputerAirData.cpp direkt eingebunden (mit allen Teilrechnern der Bibliothek),
// wie GlideComputer::ProcessGPS: ProcessBasic, FlightTimes, TakeoffLanding(ResetFlight(false)), ProcessVertical.
// Kopf: TYP nwp (lat lon elev has_elev type)* polar_kind bugs ballast circ zig ext wave cthr rthr utc_min aeff has_terrain seed nsteps
// Schritt: Standardschritt (siehe k1_common.hpp) + x[0..5] (g_load vr_bearing vr_dist nl_bearing nl_dist flight_mode) + xf + 6 Datumszahlen (y m d h mi s)
//   e: 0 gps_vario 1 energy_height 2 te_altitude 3 ext_bearing 4 ext_norm 5 man_bearing 6 man_norm 7 mc_extra(ungenutzt)
//   f2: 0 acc_avail 1 acc_real 2 ext_wind 3 man_wind 4 replay 5 ResetFlight(true) 6 ResetFlight(false) 7 ResetStats
//       8 vr_valid 9 nl_valid 10 ext_trigger_cruise 11 pressure_available 12 noise_avail
#define EstimateThermalBase EstimateThermalBaseK12
#include "k1_common.hpp"
#include "Computer/ThermalBase.cpp"
#include "Computer/GlideComputerAirData.cpp"
#include "Engine/Waypoint/Waypoints.hpp"
#include "Engine/Waypoint/Waypoint.hpp"
#include "Engine/GlideSolvers/GlidePolar.hpp"
#include "Computer/Wind/Settings.hpp"
#include "Geo/SpeedVector.hpp"
#include "Geo/GeoVector.hpp"
#include "Terrain/RasterTerrain.hpp"
#include "time/Zone.hxx"
#include "TeamCode/Settings.hpp"
#include "Airspace/AirspaceComputerSettings.hpp"
#include "Computer/ThermalRecency.hpp"
#include "NMEA/ClimbHistory.hpp"
#include <cmath>
int GetTimeZoneOffset() noexcept { return 0; }
void TeamCodeSettings::SetDefaults() {}
void AirspaceComputerSettings::SetDefaults() {}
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

static void sv(std::string &o, const SpeedVector &v) { k1_ang(o, v.bearing); k1_d(o, v.norm); }
static void climb(std::string &o, const OneClimbInfo &c) {
  k1_ts(o, c.start_time); k1_ts(o, c.end_time); k1_d(o, c.duration.count()); k1_d(o, c.gain); k1_d(o, c.start_altitude); k1_d(o, c.lift_rate);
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
    unsigned pk, circ, zig, ext, wave_en, aeff, has_terrain, n; int utc_min; std::string bugs, ballast, cthr, rthr; unsigned long long seed;
    in >> pk >> bugs >> ballast >> circ >> zig >> ext >> wave_en >> cthr >> rthr >> utc_min >> aeff >> has_terrain >> seed >> n;
    g_seed = seed;
    RasterTerrain terr;
    ComputerSettings settings; std::memset(&settings, 0, sizeof settings);
    settings.polar.glide_polar_task = pk ? GlidePolar(1.0, k1_h2d(bugs), k1_h2d(ballast)) : GlidePolar::Invalid();
    settings.wind.circling_wind = circ; settings.wind.zig_zag_wind = zig; settings.wind.external_wind = ext;
    settings.wind.manual_wind_available.Clear();
    settings.wave.enabled = wave_en;
    settings.circling.SetDefaults();
    settings.circling.cruise_to_circling_mode_switch_threshold = std::chrono::duration<double>(k1_h2d(cthr));
    settings.circling.circling_to_cruise_mode_switch_threshold = std::chrono::duration<double>(k1_h2d(rthr));
    settings.utc_offset = RoughTimeDelta::FromMinutes(utc_min);
    settings.average_eff_time = (AverageEffTime)aeff;
    auto *ad = (GlideComputerAirData *)std::memset(::operator new(sizeof(GlideComputerAirData)), 0, sizeof(GlideComputerAirData));
    new (ad) GlideComputerAirData(wps);
    if (has_terrain) ad->SetTerrain(&terr);
    auto *basic = mk<MoreData>(); basic->Reset();
    auto *calc = mk<DerivedInfo>(); calc->Reset();
    calc->flight.Reset();
    ad->ResetFlight(*calc, true);

    std::string o;
    for (unsigned s = 0; s < n; s++) {
      K1Step st; if (!k1_read_step(in, st)) { o += " FEHLER"; break; }
      double x[6]; std::string t; for (int i = 0; i < 6; i++) { in >> t; x[i] = k1_h2d(t); }
      unsigned xf, dt[6]; in >> xf >> dt[0] >> dt[1] >> dt[2] >> dt[3] >> dt[4] >> dt[5];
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
      basic->date_time_utc = BrokenDateTime(dt[0], dt[1], dt[2], dt[3], dt[4], dt[5]);
      calc->task_stats.current_leg.vector_remaining = ((st.f2 >> 8) & 1) ? GeoVector(x[2], Angle::Degrees(x[1])) : GeoVector::Invalid();
      calc->task_stats.current_leg.next_leg_vector = ((st.f2 >> 9) & 1) ? GeoVector(x[4], Angle::Degrees(x[3])) : GeoVector::Invalid();

      if ((st.f2 >> 5) & 1) ad->ResetFlight(*calc, true);
      if ((st.f2 >> 6) & 1) ad->ResetFlight(*calc, false);
      if ((st.f2 >> 7) & 1) ad->ResetStats();

      const bool last_flying = calc->flight.flying;
      ad->ProcessBasic(*basic, *calc, settings);
      ad->FlightTimes(*basic, *calc, settings);
      if (calc->flight.flying && !last_flying) ad->ResetFlight(*calc, false);
      ad->ProcessVertical(*basic, *calc, settings);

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

      if (!getenv("K1FULL")) { uint64_t hv = 1469598103934665603ULL; for (unsigned char ch : o) hv = (hv ^ ch) * 1099511628211ULL;
        char b[40]; snprintf(b, sizeof b, ";%016llx", (unsigned long long)hv); o = b; }
      o = o0 + o;
    }
    std::cout << o << "\n";
  }
}
