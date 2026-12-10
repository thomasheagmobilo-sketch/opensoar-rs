// Treiber k11_stats: ORIGINAL StatsComputer + FlightStatistics (+ Math/LeastSquares, ConvexFilter, Histogram, XYDataStore) und LogComputer.
// Fall "stats": stats n; Schritt: op time clock lat lon bits navalt ftime takeoff tterr varavg islow mode cst crst lts lte dur gain salt lift mc
//   op: 0 DoLogging 1 ProcessClimbEvents 2 ResetFlight(false) 3 ResetFlight(true) 4 StartTask 5 DoLogging+ProcessClimbEvents
//   bits: 0 flying 1 task_valid 2 final_glide 3 location_available 4 baro_alt_avail 5 gps_alt_avail 6 circling(mc-Angleich)
//         7 cst undef 8 crst undef 9 lts undef 10 lte undef 11 takeoff undef
// Fall "log": log has_logger n; Schritt: op time clock lat lon bits cs cr
//   op: 0 Run 1 Reset 2 StartTask 3 SetFastLogging;  bits: 0 location_available 1 circling
#include "k11_common.hpp"
#include "FlightStatistics.cpp"
#include "Computer/StatsComputer.cpp"
#include "Computer/LogComputer.cpp"
#include "Logger/Settings.hpp"

static void ls_dump(std::string &o, const LeastSquares &l) {
  k1_i(o, l.GetCount());
  if (!l.IsEmpty()) { k1_d(o, l.GetMinY()); k1_d(o, l.GetMaxY()); k1_d(o, l.GetAverageY()); }
  if (l.GetCount() > 1) k1_d(o, l.GetVarY());
}
static void cf_dump(std::string &o, const ConvexFilter &c) {
  k1_i(o, c.IsEmpty()); k1_i(o, c.HasResult());
  if (!c.IsEmpty()) { k1_d(o, c.GetLastY()); k1_d(o, c.GetMinY()); k1_d(o, c.GetMaxY()); k1_d(o, c.GetAverageY()); }
  if (c.GetCount() > 1) k1_d(o, c.GetVarY());
}

static void stats_case(std::istringstream &in, std::string &o) {
  unsigned n; in >> n;
  auto *sc = mk<StatsComputer>();
  auto *basic = mk<MoreData>(); basic->Reset();
  auto *calc = mk<DerivedInfo>(); calc->Reset();
  sc->ResetFlight(true);
  for (unsigned s = 0; s < n; s++) {
    unsigned op, bits, mode; std::string t[19];
    in >> op >> t[0] >> t[1] >> t[2] >> t[3] >> bits >> t[4] >> t[5] >> t[6] >> t[7] >> t[8] >> t[9] >> mode
       >> t[10] >> t[11] >> t[12] >> t[13] >> t[14] >> t[15] >> t[16] >> t[17] >> t[18];
    basic->time = TimeStamp(FloatDuration(k1_h2d(t[0])));
    basic->clock = TimeStamp(FloatDuration(k1_h2d(t[1])));
    basic->location = k1_geo(k1_h2d(t[2]), k1_h2d(t[3]));
    if ((bits >> 3) & 1) basic->location_available.Update(basic->clock); else basic->location_available.Clear();
    if ((bits >> 4) & 1) basic->baro_altitude_available.Update(basic->clock); else basic->baro_altitude_available.Clear();
    if ((bits >> 5) & 1) basic->gps_altitude_available.Update(basic->clock); else basic->gps_altitude_available.Clear();
    basic->nav_altitude = k1_h2d(t[4]);
    calc->flight.flying = bits & 1;
    calc->task_stats.task_valid = (bits >> 1) & 1;
    calc->task_stats.flight_mode_final_glide = (bits >> 2) & 1;
    calc->flight.flight_time = FloatDuration(k1_h2d(t[5]));
    calc->flight.takeoff_time = ((bits >> 11) & 1) ? TimeStamp::Undefined() : TimeStamp(FloatDuration(k1_h2d(t[6])));
    calc->terrain_altitude = k1_h2d(t[7]);
    calc->average = k1_h2d(t[8]);
    calc->task_stats.inst_speed_slow = k1_h2d(t[9]);
    calc->turn_mode = (CirclingMode)mode;
    calc->circling = (bits >> 6) & 1;
    calc->climb_start_time = ((bits >> 7) & 1) ? TimeStamp::Undefined() : TimeStamp(FloatDuration(k1_h2d(t[10])));
    calc->cruise_start_time = ((bits >> 8) & 1) ? TimeStamp::Undefined() : TimeStamp(FloatDuration(k1_h2d(t[11])));
    auto &lt = calc->last_thermal;
    lt.start_time = ((bits >> 9) & 1) ? TimeStamp::Undefined() : TimeStamp(FloatDuration(k1_h2d(t[12])));
    lt.end_time = ((bits >> 10) & 1) ? TimeStamp::Undefined() : TimeStamp(FloatDuration(k1_h2d(t[13])));
    lt.duration = FloatDuration(k1_h2d(t[14]));
    lt.gain = k1_h2d(t[15]); lt.start_altitude = k1_h2d(t[16]); lt.lift_rate = k1_h2d(t[17]);
    double mc = k1_h2d(t[18]);
    int ret = -1;
    switch (op) {
    case 0: ret = sc->DoLogging(*basic, *calc); break;
    case 1: sc->ProcessClimbEvents(*calc); break;
    case 2: sc->ResetFlight(false); break;
    case 3: sc->ResetFlight(true); break;
    case 4: sc->StartTask(*basic); break;
    case 5: ret = sc->DoLogging(*basic, *calc); sc->ProcessClimbEvents(*calc); break;
    }
    auto &fs = sc->GetFlightStats();
    o += ";"; k1_i(o, ret);
    ls_dump(o, fs.thermal_average); ls_dump(o, fs.altitude); ls_dump(o, fs.task_speed); ls_dump(o, fs.altitude_terrain);
    cf_dump(o, fs.altitude_base); cf_dump(o, fs.altitude_ceiling);
    k1_d(o, fs.GetMinWorkingHeight()); k1_d(o, fs.GetMaxWorkingHeight());
    k1_d(o, fs.GetVarioScalePositive()); k1_d(o, fs.GetVarioScaleNegative());
    k1_d(o, fs.AverageThermalAdjusted(mc, (bits >> 6) & 1));
    k1_d(o, fs.vario_circling_histogram.GetPercentile(0.5)); k1_d(o, fs.vario_cruise_histogram.GetPercentile(0.5));
    k1_loc(o, sc->last_location);
    k1_ts(o, sc->last_climb_start_time); k1_ts(o, sc->last_cruise_start_time); k1_ts(o, sc->last_thermal_end_time);
  }
}

static void log_case(std::istringstream &in, std::string &o) {
  unsigned has, n; in >> has >> n;
  auto *lc = mk<LogComputer>();
  static Logger lg;
  if (has) lc->SetLogger(&lg);
  auto *basic = mk<MoreData>(); basic->Reset();
  auto *calc = mk<DerivedInfo>(); calc->Reset();
  auto *ls = mk<LoggerSettings>();
  lc->Reset();
  for (unsigned s = 0; s < n; s++) {
    unsigned op, bits, cs, cr; std::string t[4];
    in >> op >> t[0] >> t[1] >> t[2] >> t[3] >> bits >> cs >> cr;
    basic->time = TimeStamp(FloatDuration(k1_h2d(t[0])));
    basic->clock = TimeStamp(FloatDuration(k1_h2d(t[1])));
    basic->location = k1_geo(k1_h2d(t[2]), k1_h2d(t[3]));
    if (bits & 1) basic->location_available.Update(basic->clock); else basic->location_available.Clear();
    calc->circling = (bits >> 1) & 1;
    ls->time_step_circling = std::chrono::duration<unsigned>(cs);
    ls->time_step_cruise = std::chrono::duration<unsigned>(cr);
    int ret = -1;
    switch (op) {
    case 0: ret = lc->Run(*basic, *calc, *ls); break;
    case 1: lc->Reset(); break;
    case 2: lc->StartTask(*basic); break;
    case 3: lc->SetFastLogging(); break;
    }
    o += ";"; k1_i(o, ret); k11_flush(o);
    k1_loc(o, lc->last_location); k1_i(o, lc->fast_log_num);
  }
}

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream in(line);
    std::string typ; in >> typ; std::string o;
    if (typ == "stats") stats_case(in, o);
    else if (typ == "log") log_case(in, o);
    std::cout << o << "\n";
  }
}
