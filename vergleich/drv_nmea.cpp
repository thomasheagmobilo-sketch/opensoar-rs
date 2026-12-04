// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber für nmea: ruft das ORIGINAL-C++ (NMEAParser, NMEAInfo, Checksum, FLARM).
// Eingabe je Zeile: <kategorie> <liste1> [<liste2>|-]; Liste = Sätze "x"+Hex, durch ',' getrennt, "-" = leer.
// Ausgabe: je Satz "R<0|1>" + Dump aller NMEAInfo-Felder; danach Expire-Dumps (7/40/400/4000 s) und
// optional Complement(liste2). NMEAInfo wird nullinitialisiert (kein UB), dann Reset(), clock deterministisch.
#include <algorithm>
#include <array>
#include <cassert>
#include <chrono>
#include <cmath>
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <iostream>
#include <memory>
#include <sstream>
#include <string>
#include <vector>
#include <list>
#include <optional>
#include <span>
#include <string_view>
#include <functional>
#include <map>
#include <set>
#include <type_traits>
#include <utility>
#include <limits>
#include <iterator>
#include <tuple>
#include <atomic>
#define private public
#include "NMEA/Info.hpp"
#include "NMEA/Checksum.hpp"
#include "Device/Parser.hpp"
#include "NMEA/InputLine.hpp"
#include "io/CSVLine.hpp"
#undef private

static std::string out;
static void U(uint64_t x) { char b[24]; std::snprintf(b, sizeof b, "%llx ", (unsigned long long)x); out += b; }
static void I(int32_t x) { U((uint32_t)x); }
static void D(double d) { uint64_t u; std::memcpy(&u, &d, 8); U(u); }
static void A(const Angle &a) { D(a.Native()); }
static void V(const Validity &v) { U(v.ToInteger()); }
static void T(const TimeStamp &t) { D(t.ToDuration().count()); }
static void S(const char *s) { out += 's'; char b[4]; for (; *s; ++s) { std::snprintf(b, sizeof b, "%02x", (unsigned char)*s); out += b; } out += ' '; }
static void G(const GeoPoint &g) { A(g.longitude); A(g.latitude); }
static void SV(const SpeedVector &s) { A(s.bearing); D(s.norm); }
static void P(const AtmosphericPressure &p) { D(p.GetHectoPascal()); }

template <class T> static uint64_t raw(const T &x) { static_assert(sizeof(T) <= 8 && std::is_trivially_copyable_v<T>); uint64_t r = 0; std::memcpy(&r, &x, sizeof(T)); return r; }

static void dump(const NMEAInfo &n) {
  T(n.clock); V(n.alive);
  U(uint8_t(n.gps.fix_quality)); V(n.gps.fix_quality_available);
  I(n.gps.satellites_used); V(n.gps.satellites_used_available);
  for (int i = 0; i < 12; i++) I(n.gps.satellite_ids[i]);
  V(n.gps.satellite_ids_available);
  D(n.gps.hdop); D(n.gps.pdop); D(n.gps.vdop);
  U(n.gps.real); U(n.gps.replay); U(n.gps.simulator); U(n.gps.nonexpiring_internal_gps);
  A(n.attitude.bank_angle); A(n.attitude.pitch_angle); A(n.attitude.heading);
  V(n.attitude.bank_angle_available); V(n.attitude.pitch_angle_available); V(n.attitude.heading_available);
  V(n.location_available); G(n.location);
  V(n.track_available); A(n.track);
  U(n.airspeed_real); V(n.ground_speed_available); V(n.airspeed_available);
  D(n.ground_speed); D(n.true_airspeed); D(n.indicated_airspeed);
  V(n.gps_altitude_available); D(n.gps_altitude);
  P(n.static_pressure); V(n.static_pressure_available);
  P(n.pitot_pressure); V(n.pitot_pressure_available);
  P(n.dyn_pressure); V(n.dyn_pressure_available);
  D(n.sensor_calibration_offset); D(n.sensor_calibration_factor); V(n.sensor_calibration_available);
  V(n.baro_altitude_available); D(n.baro_altitude); D(n.pressure_altitude); V(n.pressure_altitude_available);
  U(n.baro_altitude_weak); U(n.pressure_altitude_weak);
  V(n.time_available); T(n.time);
  U(n.date_time_utc.year); U(n.date_time_utc.month); U(n.date_time_utc.day);
  U((uint8_t)n.date_time_utc.day_of_week);
  U(n.date_time_utc.hour); U(n.date_time_utc.minute); U(n.date_time_utc.second);
  V(n.noncomp_vario_available); V(n.total_energy_vario_available); V(n.netto_vario_available);
  D(n.noncomp_vario); D(n.total_energy_vario); D(n.netto_vario);
  V(n.external_wind_available); SV(n.external_wind);
  V(n.external_instantaneous_wind_available); SV(n.external_instantaneous_wind);
  V(n.variation_available); A(n.variation);
  V(n.heart_rate_available); U(n.heart_rate);
  V(n.engine_noise_level_available); U(n.engine_noise_level);
  V(n.voltage_available); D(n.voltage);
  V(n.battery_level_available); D(n.battery_level);
  D(n.stall_ratio); V(n.stall_ratio_available);
  // FLARM
  const FlarmData &f = n.flarm;
  V(f.error.available); U((uint8_t)f.error.severity); U((uint16_t)f.error.code);
  V(f.version.available); S(f.version.hardware_version.c_str()); S(f.version.software_version.c_str());
  S(f.version.obstacle_version.c_str());
  V(f.hardware.available); S(f.hardware.device_type.c_str()); S(f.hardware.capabilities.c_str());
  U(f.status.rx); U(f.status.tx); U((uint8_t)f.status.gps); U((uint8_t)f.status.alarm_level); V(f.status.available);
  V(f.traffic.modified); V(f.traffic.new_traffic); U(f.traffic.list.size());
  for (unsigned i = 0; i < f.traffic.list.size(); i++) {
    const FlarmTraffic &t = f.traffic.list[i];
    G(t.location); D(t.turn_rate); D(t.climb_rate); D(t.climb_rate_avg30s);
    D(t.relative_north); D(t.relative_east); V(t.valid); U(raw(t.id)); U(raw(t.distance));
    U(raw(t.track)); U(raw(t.speed)); U(raw(t.altitude)); U(raw(t.relative_altitude));
    S(t.name.c_str()); U((uint8_t)t.alarm_level); U((uint8_t)t.type);
    U(t.stealth); U(t.location_available); U(t.track_received); U(t.speed_received);
    U(t.altitude_available); U(t.turn_rate_received); U(t.climb_rate_received); U(t.climb_rate_avg30s_available);
  }
  out += "| ";
}

static std::string unhex(const std::string &s) {
  std::string r;
  for (size_t i = 1; i + 2 <= s.size(); i += 2) r.push_back((char)std::stoi(s.substr(i, 2), nullptr, 16));
  return r;
}

static std::vector<std::string> split_list(const std::string &t) {
  std::vector<std::string> v;
  if (t == "-" || t.empty()) return v;
  size_t p = 0;
  while (true) {
    size_t q = t.find(',', p);
    v.push_back(unhex(t.substr(p, q == std::string::npos ? std::string::npos : q - p)));
    if (q == std::string::npos) break;
    p = q + 1;
  }
  return v;
}

static void fresh(NMEAInfo &info) {
  std::memset(&info, 0, sizeof info);
  info.Reset();
  info.clock = TimeStamp{FloatDuration{1.25}};
}

static double run_list(NMEAParser &parser, NMEAInfo &info, const std::vector<std::string> &sents, double base, bool show) {
  double c = base;
  for (size_t k = 0; k < sents.size(); k++) {
    c = base + (k + 1) * 1.25;
    info.clock = TimeStamp{FloatDuration{c}};
    bool r = parser.ParseLine(sents[k].c_str(), info);
    if (show) { out += r ? "R1 " : "R0 "; dump(info); }
  }
  return c;
}


// ---------------- Einheitenmodus: Zeile "U <op> ..." ----------------
static std::string hexs(std::string_view v) { out += 'x'; char b[4]; for (unsigned char c : v) { std::snprintf(b, sizeof b, "%02x", c); out += b; } out += ' '; return {}; }
static void Bo(bool b) { out += b ? "t " : "f "; }
static std::vector<std::string> tok(const std::string &line) {
  std::istringstream in(line); std::vector<std::string> v; std::string t; while (in >> t) v.push_back(t); return v;
}
static std::vector<std::string> splitc(const std::string &t, char c) {
  std::vector<std::string> v; size_t p = 0;
  while (true) { size_t q = t.find(c, p); v.push_back(t.substr(p, q == std::string::npos ? q : q - p)); if (q == std::string::npos) break; p = q + 1; }
  return v;
}
template <class L> static bool csv_op(L &l, char op) {
  switch (op) {
  case 'v': hexs(l.ReadView()); break;
  case 's': l.Skip(); break;
  case 'n': l.Skip(2); break;
  case 'f': U((uint8_t)l.ReadFirstChar()); break;
  case 'o': U((uint8_t)l.ReadOneChar()); break;
  case 'r': { char d[6]; std::memset(d, 0x7f, sizeof d); l.Read(d, sizeof d); hexs(std::string_view(d, strnlen(d, 6))); break; }
  case 'c': Bo(l.ReadCompare("AB")); break;
  case 'l': U((uint64_t)l.Read((long)77)); break;
  case 'i': I(l.Read((int)-5)); break;
  case 'b': Bo(l.Read(true)); break;
  case 'd': D(l.Read(1.5)); break;
  case 'h': U(l.ReadHex(0x99u)); break;
  case 'D': { double x = 3.25; bool r = l.ReadChecked(x); Bo(r); D(x); break; }
  case 'L': { long x = -9; bool r = l.ReadChecked(x); Bo(r); U((uint64_t)x); break; }
  case 'W': { unsigned long x = 9; bool r = l.ReadChecked(x); Bo(r); U(x); break; }
  case 'N': { unsigned x = 9; bool r = l.ReadChecked(x); Bo(r); U(x); break; }
  case 'H': { unsigned x = 9; bool r = l.ReadHexChecked(x); Bo(r); U(x); break; }
  case 'C': { double x = 4.5; bool r = l.ReadCheckedCompare(x, "XY"); Bo(r); D(x); break; }
  case 'e': Bo(l.IsEmpty()); break;
  case 'R': hexs(l.Rest()); break;
  default: return false;
  }
  return true;
}
static void unit_line(const std::vector<std::string> &t) {
  const std::string &op = t.size() > 1 ? t[1] : "";
  if (op == "ck") {
    std::string s = t.size() > 2 ? unhex(t[2]) : "";
    U((uint8_t)NMEAChecksum(std::string_view(s)));
    Bo(VerifyNMEAChecksum(s.c_str()));
    /* Append nur ohne '*' im Text: Mac-Zweig (__APPLE__) von AppendNMEAChecksum bricht beim ersten '*' ab */
    if (s.find('*') == std::string::npos) {
      std::string b = s; b.resize(s.size() + 8);
      AppendNMEAChecksum(b.data());
      hexs(std::string_view(b.c_str()));
    }
  } else if (op == "csv" || op == "inp") {
    std::string line = t.size() > 2 ? unhex(t[2]) : "";
    std::string ops = t.size() > 3 ? t[3] : "";
    if (op == "csv") {
      CSVLine l(line.c_str());
      for (char c : ops) { out += c; out += ':'; csv_op(l, c); hexs(l.Rest()); }
    } else {
      NMEAInputLine l(line.c_str());
      for (char c : ops) {
        out += c; out += ':';
        if (c == 'B') { Angle a = Angle::Zero(); bool r = l.ReadBearing(a); Bo(r); A(a); }
        else if (c == 'K' || c == 'S') {
          SpeedVector sv(Angle::Zero(), 0.0);
          bool r = c == 'K' ? l.ReadSpeedVectorKPH(sv) : l.ReadSwappedSpeedVectorKPH(sv);
          Bo(r); SV(sv);
        } else csv_op(l, c);
        hexs(l.Rest());
      }
    }
  } else if (op == "info") {
    NMEAInfo n; fresh(n);
    auto ops = splitc(t.size() > 2 ? t[2] : "", ',');
    double clk = 1.25;
    for (auto &o : ops) {
      if (o.empty()) continue;
      auto a = splitc(o, ':');
      auto f = [&](size_t i) { return i < a.size() ? std::stod(a[i]) : 0.0; };
      clk += 1.25; n.clock = TimeStamp{FloatDuration{clk}};
      const std::string &c = a[0];
      if (c == "T") n.ProvideTime(TimeStamp{FloatDuration{f(1)}});
      else if (c == "DA") n.ProvideDate(BrokenDate((unsigned)f(1), (unsigned)f(2), (unsigned)f(3)));
      else if (c == "BT") n.ProvideBaroAltitudeTrue(f(1));
      else if (c == "WB") n.ProvideWeakBaroAltitude(f(1));
      else if (c == "CB") n.ClearWeakBaroAltitude();
      else if (c == "PT") n.ProvidePressureAltitude(f(1));
      else if (c == "WP") n.ProvideWeakPressureAltitude(f(1));
      else if (c == "CP") n.ClearWeakPressureAltitude();
      else if (c == "SP") n.ProvideStaticPressure(AtmosphericPressure::HectoPascal(f(1)));
      else if (c == "DP") n.ProvideDynamicPressure(AtmosphericPressure::HectoPascal(f(1)));
      else if (c == "PI") n.ProvidePitotPressure(AtmosphericPressure::HectoPascal(f(1)));
      else if (c == "SC") n.ProvideSensorCalibration(f(1), f(2));
      else if (c == "BA") n.ProvideBothAirspeeds(f(1), f(2));
      else if (c == "TW") n.ProvideTrueAirspeedWithAltitude(f(1), f(2));
      else if (c == "IW") n.ProvideIndicatedAirspeedWithAltitude(f(1), f(2));
      else if (c == "TA") n.ProvideTrueAirspeed(f(1));
      else if (c == "IA") n.ProvideIndicatedAirspeed(f(1));
      else if (c == "NV") n.ProvideNoncompVario(f(1));
      else if (c == "TE") n.ProvideTotalEnergyVario(f(1));
      else if (c == "NT") n.ProvideNettoVario(f(1));
      else if (c == "EW") n.ProvideExternalWind(SpeedVector(Angle::Degrees(f(1)), f(2)));
      else if (c == "EI") n.ProvideExternalInstantaneousWind(SpeedVector(Angle::Degrees(f(1)), f(2)));
      else if (c == "FL") n.SetFakeLocation(GeoPoint(Angle::Degrees(f(1)), Angle::Degrees(f(2))), f(3));
      else if (c == "GS") { n.ground_speed = f(1); n.ground_speed_available.Update(n.clock); }
      else if (c == "LA") { n.location = GeoPoint(Angle::Degrees(f(1)), Angle::Degrees(f(2))); n.location_available.Update(n.clock); }
      else if (c == "GA") { n.gps_altitude = f(1); n.gps_altitude_available.Update(n.clock); }
      Bo(n.MovementDetected());
      GeoPoint g = n.GetLocationOrInvalid(); G(g); Bo(g.IsValid());
      auto al = n.GetAnyAltitude(); Bo(al.has_value()); D(al ? *al : 0.0);
    }
    dump(n);
  } else if (op == "val") {
    Validity a, b; a.Clear(); b.Clear();
    auto ops = splitc(t.size() > 2 ? t[2] : "", ',');
    for (auto &o : ops) {
      if (o.empty()) continue;
      auto x = splitc(o, ':');
      auto f = [&](size_t i) { return i < x.size() ? std::stod(x[i]) : 0.0; };
      auto ms = [&](size_t i) { return std::chrono::milliseconds((long long)f(i)); };
      out += x[0]; out += ':';
      const std::string &c = x[0];
      if (c == "ua") a.Update(TimeStamp{FloatDuration{f(1)}});
      else if (c == "ub") b.Update(TimeStamp{FloatDuration{f(1)}});
      else if (c == "ca") a.Clear();
      else if (c == "cb") b.Clear();
      else if (c == "xa") Bo(a.Expire(TimeStamp{FloatDuration{f(1)}}, ms(2)));
      else if (c == "oa") Bo(a.IsOlderThan(TimeStamp{FloatDuration{f(1)}}, ms(2)));
      else if (c == "m") Bo(a.Modified(b));
      else if (c == "p") Bo(a.Complement(b));
      else if (c == "fa") Bo(a.FixTimeWarp(b, ms(1)));
      else if (c == "fd") Bo(a.FixTimeWarp(b));
      else if (c == "ia") Bo(a.IsValid());
      U(a.ToInteger()); U(b.ToInteger());
    }
  } else if (op == "cmp") {
    std::string bits = t.size() > 2 ? t[2] : "";
    bits.resize(2 * 32, '0');
    NMEAInfo A, B; fresh(A); fresh(B);
    A.clock = TimeStamp{FloatDuration{10.0}}; B.clock = TimeStamp{FloatDuration{20.0}};
    A.gps.satellites_used = 3; B.gps.satellites_used = 7;
    if (bits[0] == '1') A.alive.Update(A.clock);
    if (bits[32] == '1') B.alive.Update(B.clock);
    { NMEAInfo &n = A;
if (bits[1] == '1') { double v = 1.25 + 0; n.time = TimeStamp{FloatDuration{v}}; n.time_available.Update(n.clock); }
if (bits[2] == '1') { double v = 1.25 + 1; n.location = GeoPoint(Angle::Degrees(v), Angle::Degrees(v + 1)); n.location_available.Update(n.clock); }
if (bits[3] == '1') { double v = 1.25 + 2; n.track = Angle::Degrees(v); n.track_available.Update(n.clock); }
if (bits[4] == '1') { double v = 1.25 + 3; n.ground_speed = v; n.ground_speed_available.Update(n.clock); }
if (bits[5] == '1') { double v = 1.25 + 4; n.airspeed_real = true; }
if (bits[6] == '1') { double v = 1.25 + 5; n.true_airspeed = v; n.indicated_airspeed = v; n.airspeed_available.Update(n.clock); }
if (bits[7] == '1') { double v = 1.25 + 6; n.gps_altitude = v; n.gps_altitude_available.Update(n.clock); }
if (bits[8] == '1') { double v = 1.25 + 7; n.static_pressure = AtmosphericPressure::HectoPascal(v); n.static_pressure_available.Update(n.clock); }
if (bits[9] == '1') { double v = 1.25 + 8; n.dyn_pressure = AtmosphericPressure::HectoPascal(v); n.dyn_pressure_available.Update(n.clock); }
if (bits[10] == '1') { double v = 1.25 + 9; n.pitot_pressure = AtmosphericPressure::HectoPascal(v); n.pitot_pressure_available.Update(n.clock); }
if (bits[11] == '1') { double v = 1.25 + 10; n.sensor_calibration_factor = v; n.sensor_calibration_offset = v; n.sensor_calibration_available.Update(n.clock); }
if (bits[12] == '1') { double v = 1.25 + 11; n.baro_altitude = v; n.baro_altitude_available.Update(n.clock); }
if (bits[13] == '1') { double v = 1.25 + 12; n.pressure_altitude = v; n.pressure_altitude_available.Update(n.clock); }
if (bits[14] == '1') { double v = 1.25 + 13; n.noncomp_vario = v; n.noncomp_vario_available.Update(n.clock); }
if (bits[15] == '1') { double v = 1.25 + 14; n.total_energy_vario = v; n.total_energy_vario_available.Update(n.clock); }
if (bits[16] == '1') { double v = 1.25 + 15; n.netto_vario = v; n.netto_vario_available.Update(n.clock); }
if (bits[17] == '1') { double v = 1.25 + 16; n.external_wind = SpeedVector(Angle::Degrees(v), v); n.external_wind_available.Update(n.clock); }
if (bits[18] == '1') { double v = 1.25 + 17; n.external_instantaneous_wind = SpeedVector(Angle::Degrees(v), v); n.external_instantaneous_wind_available.Update(n.clock); }
if (bits[19] == '1') { double v = 1.25 + 18; n.variation = Angle::Degrees(v); n.variation_available.Update(n.clock); }
if (bits[20] == '1') { double v = 1.25 + 19; n.heart_rate = (unsigned)v; n.heart_rate_available.Update(n.clock); }
if (bits[27] == '1') { double v = 1.25 + 26; n.engine_noise_level = (unsigned)v; n.engine_noise_level_available.Update(n.clock); }
if (bits[28] == '1') { double v = 1.25 + 27; n.voltage = v; n.voltage_available.Update(n.clock); }
if (bits[29] == '1') { double v = 1.25 + 28; n.battery_level = v; n.battery_level_available.Update(n.clock); }
if (bits[30] == '1') { double v = 1.25 + 29; n.stall_ratio = v; n.stall_ratio_available.Update(n.clock); }
if (bits[31] == '1') { double v = 1.25 + 30; n.flarm.hardware.device_type = "FW30"; n.flarm.hardware.capabilities = "FW30"; n.flarm.hardware.available.Update(n.clock); }
    }
    { NMEAInfo &n = B;
if (bits[33] == '1') { double v = 2.25 + 0; n.time = TimeStamp{FloatDuration{v}}; n.time_available.Update(n.clock); }
if (bits[34] == '1') { double v = 2.25 + 1; n.location = GeoPoint(Angle::Degrees(v), Angle::Degrees(v + 1)); n.location_available.Update(n.clock); }
if (bits[35] == '1') { double v = 2.25 + 2; n.track = Angle::Degrees(v); n.track_available.Update(n.clock); }
if (bits[36] == '1') { double v = 2.25 + 3; n.ground_speed = v; n.ground_speed_available.Update(n.clock); }
if (bits[37] == '1') { double v = 2.25 + 4; n.airspeed_real = true; }
if (bits[38] == '1') { double v = 2.25 + 5; n.true_airspeed = v; n.indicated_airspeed = v; n.airspeed_available.Update(n.clock); }
if (bits[39] == '1') { double v = 2.25 + 6; n.gps_altitude = v; n.gps_altitude_available.Update(n.clock); }
if (bits[40] == '1') { double v = 2.25 + 7; n.static_pressure = AtmosphericPressure::HectoPascal(v); n.static_pressure_available.Update(n.clock); }
if (bits[41] == '1') { double v = 2.25 + 8; n.dyn_pressure = AtmosphericPressure::HectoPascal(v); n.dyn_pressure_available.Update(n.clock); }
if (bits[42] == '1') { double v = 2.25 + 9; n.pitot_pressure = AtmosphericPressure::HectoPascal(v); n.pitot_pressure_available.Update(n.clock); }
if (bits[43] == '1') { double v = 2.25 + 10; n.sensor_calibration_factor = v; n.sensor_calibration_offset = v; n.sensor_calibration_available.Update(n.clock); }
if (bits[44] == '1') { double v = 2.25 + 11; n.baro_altitude = v; n.baro_altitude_available.Update(n.clock); }
if (bits[45] == '1') { double v = 2.25 + 12; n.pressure_altitude = v; n.pressure_altitude_available.Update(n.clock); }
if (bits[46] == '1') { double v = 2.25 + 13; n.noncomp_vario = v; n.noncomp_vario_available.Update(n.clock); }
if (bits[47] == '1') { double v = 2.25 + 14; n.total_energy_vario = v; n.total_energy_vario_available.Update(n.clock); }
if (bits[48] == '1') { double v = 2.25 + 15; n.netto_vario = v; n.netto_vario_available.Update(n.clock); }
if (bits[49] == '1') { double v = 2.25 + 16; n.external_wind = SpeedVector(Angle::Degrees(v), v); n.external_wind_available.Update(n.clock); }
if (bits[50] == '1') { double v = 2.25 + 17; n.external_instantaneous_wind = SpeedVector(Angle::Degrees(v), v); n.external_instantaneous_wind_available.Update(n.clock); }
if (bits[51] == '1') { double v = 2.25 + 18; n.variation = Angle::Degrees(v); n.variation_available.Update(n.clock); }
if (bits[52] == '1') { double v = 2.25 + 19; n.heart_rate = (unsigned)v; n.heart_rate_available.Update(n.clock); }
if (bits[59] == '1') { double v = 2.25 + 26; n.engine_noise_level = (unsigned)v; n.engine_noise_level_available.Update(n.clock); }
if (bits[60] == '1') { double v = 2.25 + 27; n.voltage = v; n.voltage_available.Update(n.clock); }
if (bits[61] == '1') { double v = 2.25 + 28; n.battery_level = v; n.battery_level_available.Update(n.clock); }
if (bits[62] == '1') { double v = 2.25 + 29; n.stall_ratio = v; n.stall_ratio_available.Update(n.clock); }
if (bits[63] == '1') { double v = 2.25 + 30; n.flarm.hardware.device_type = "FW30"; n.flarm.hardware.capabilities = "FW30"; n.flarm.hardware.available.Update(n.clock); }
    }
    A.Complement(B);
    dump(A);
  } else if (op == "cmp2") {
    std::string bits = t.size() > 2 ? t[2] : "";
    bits.resize(12, '0');
    NMEAInfo A, B; fresh(A); fresh(B);
    A.clock = TimeStamp{FloatDuration{10.0}}; B.clock = TimeStamp{FloatDuration{20.0}};
    for (int side = 0; side < 2; side++) {
      NMEAInfo &n = side ? B : A; int o = side ? 5 : 0; double base = side ? 2.5 : 1.5;
      if (bits[o] == '1') { n.engine.ignitions_per_second = (float)base; n.engine.ignitions_per_second_available.Update(n.clock); }
      if (bits[o + 1] == '1') { n.engine.revolutions_per_second = (float)(base + 1.0); n.engine.revolutions_per_second_available.Update(n.clock); }
      if (bits[o + 2] == '1') { n.engine.cht_temperature = Temperature::FromKelvin(base + 2.0); n.engine.cht_temperature_available.Update(n.clock); }
      if (bits[o + 3] == '1') { n.engine.egt_temperature = Temperature::FromKelvin(base + 3.0); n.engine.egt_temperature_available.Update(n.clock); }
      if (bits[o + 4] == '1') n.settings.swap_frequencies.Update(n.clock);
    }
    bool r1 = B.settings.ProvideBallastFraction(0.5, TimeStamp{FloatDuration{20.0}});
    bool r2 = B.settings.ProvideBallastFraction(bits[10] == '1' ? 0.5 : 0.505, TimeStamp{FloatDuration{21.0}});
    bool r3 = B.settings.ProvideBallastFraction(bits[11] == '1' ? 1.5 : 0.9, TimeStamp{FloatDuration{22.0}});
    U(r1); U(r2); U(r3);
    B.alive.Update(B.clock); A.alive.Update(A.clock);
    A.Complement(B);
    for (int k = 0; k < 2; k++) {
      U(raw(A.engine.ignitions_per_second)); V(A.engine.ignitions_per_second_available);
      U(raw(A.engine.revolutions_per_second)); V(A.engine.revolutions_per_second_available);
      D(A.engine.cht_temperature.ToKelvin()); V(A.engine.cht_temperature_available);
      D(A.engine.egt_temperature.ToKelvin()); V(A.engine.egt_temperature_available);
      V(A.settings.swap_frequencies);
      D(A.settings.ballast_fraction); V(A.settings.ballast_fraction_available);
      if (k == 0) A.engine.Expire(TimeStamp{FloatDuration{40.0}});
    }
  } else if (op == "att") {
    std::string bits = t.size() > 2 ? t[2] : "000000";
    AttitudeState x, y;
    x.Reset(); y.Reset();
    x.bank_angle = Angle::Degrees(1); x.pitch_angle = Angle::Degrees(2); x.heading = Angle::Degrees(3);
    y.bank_angle = Angle::Degrees(10); y.pitch_angle = Angle::Degrees(20); y.heading = Angle::Degrees(30);
    TimeStamp ts{FloatDuration{5.0}};
    if (bits[0] == '1') x.bank_angle_available.Update(ts);
    if (bits[1] == '1') x.pitch_angle_available.Update(ts);
    if (bits[2] == '1') x.heading_available.Update(ts);
    if (bits[3] == '1') y.bank_angle_available.Update(ts);
    if (bits[4] == '1') y.pitch_angle_available.Update(ts);
    if (bits[5] == '1') y.heading_available.Update(ts);
    x.Complement(y);
    A(x.bank_angle); A(x.pitch_angle); A(x.heading);
    V(x.bank_angle_available); V(x.pitch_angle_available); V(x.heading_available);
    x.Expire(TimeStamp{FloatDuration{20.0}});
    V(x.bank_angle_available); V(x.pitch_angle_available); V(x.heading_available);
  }
}

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream in(line);
    std::string kat, l1, l2;
    in >> kat >> l1 >> l2;
    out.clear();
    if (kat == "U") { unit_line(tok(line)); std::cout << out << "\n"; continue; }
    NMEAInfo info; fresh(info);
    NMEAParser parser;
    auto s1 = split_list(l1);
    double last = run_list(parser, info, s1, 0.0, true);
    for (double age : {0.5, 1.5, 3.2, 7.0, 40.0, 400.0, 4000.0}) {
      NMEAInfo e = info;
      e.clock = TimeStamp{FloatDuration{last + age}};
      e.Expire();
      out += "E "; dump(e);
    }
    auto s2 = split_list(l2);
    if (!s2.empty()) {
      NMEAInfo i2; fresh(i2);
      NMEAParser p2;
      double last2 = run_list(p2, i2, s2, 100.0, false);
      info.alive.Update(TimeStamp{FloatDuration{last}});
      i2.alive.Update(TimeStamp{FloatDuration{last2}});
      NMEAInfo c = info;
      c.Complement(i2);
      out += "C "; dump(c);
    }
    std::cout << out << "\n";
  }
}
