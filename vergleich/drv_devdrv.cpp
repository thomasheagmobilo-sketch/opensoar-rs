// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber für device_drivers (w8a), Rahmen aus drv_nmea: ruft das ORIGINAL-C++ (NMEAParser, NMEAInfo, Checksum, FLARM).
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
#include "Device/Driver.hpp"
#include "Device/Config.hpp"
#include "Device/Port/NullPort.hpp"
#include "Device/Port/Port.hpp"
#undef private

extern std::string w8a_messages;
static std::string out;
static void U(uint64_t x) { char b[24]; std::snprintf(b, sizeof b, "%llx ", (unsigned long long)x); out += b; }
static void I(int32_t x) { U((uint32_t)x); }
static void D(double d) { if (std::isnan(d)) d = std::numeric_limits<double>::quiet_NaN(); uint64_t u; std::memcpy(&u, &d, 8); U(u); }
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
  // w8a: in w7a nicht verglichene Felder
  U(n.acceleration.available); U(n.acceleration.real); D(n.acceleration.g_load);
  {
    const ExternalSettings &e = n.settings;
    V(e.mac_cready_available); D(e.mac_cready);
    V(e.ballast_fraction_available); D(e.ballast_fraction);
    V(e.ballast_overload_available); D(e.ballast_overload);
    V(e.wing_loading_available); D(e.wing_loading);
    D(e.ballast_litres); V(e.ballast_litres_available);
    V(e.bugs_available); D(e.bugs);
    V(e.qnh_available); P(e.qnh);
    V(e.volume_available); U(e.volume);
    V(e.has_active_frequency); U(raw(e.active_frequency)); S(e.active_freq_name.c_str());
    V(e.has_standby_frequency); U(raw(e.standby_frequency)); S(e.standby_freq_name.c_str());
    V(e.swap_frequencies);
    V(e.has_transponder_code); U(raw(e.transponder_code));
    V(e.has_transponder_mode); U((uint8_t)e.transponder_mode.mode);
  }
  U(n.temperature_available); D(n.temperature.ToKelvin());
  U(n.humidity_available); D(n.humidity);
  U((uint8_t)n.switch_state.flight_mode); U((uint8_t)n.switch_state.flap_position);
  U((uint8_t)n.switch_state.user_switch); U((uint8_t)n.switch_state.airbrake_state);
  U(n.switch_state.vega.inputs); U(n.switch_state.vega.outputs);
  S(n.device.product.c_str()); S(n.device.serial.c_str()); S(n.device.hardware_version.c_str()); S(n.device.software_version.c_str());
  S(n.secondary_device.product.c_str()); S(n.secondary_device.serial.c_str()); S(n.secondary_device.hardware_version.c_str()); S(n.secondary_device.software_version.c_str());
  {
    const EngineState &g = n.engine;
    V(g.ignitions_per_second_available); D((double)g.ignitions_per_second);
    V(g.revolutions_per_second_available); D((double)g.revolutions_per_second);
    V(g.cht_temperature_available); D(g.cht_temperature.ToKelvin());
    V(g.egt_temperature_available); D(g.egt_temperature.ToKelvin());
  }
  S(w8a_messages.c_str());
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

struct Drv { const char *kat; const DeviceRegister *reg; };
#define X(n) extern const struct DeviceRegister n;
X(flarm_driver) X(lx_eos_driver) X(flytec_driver) X(larus_driver) X(vega_driver) X(open_vario_driver)
X(ew_microrecorder_driver) X(xcv_driver) X(bluefly_driver) X(altair_pro_driver)
X(xctracer_driver) X(acd_driver) X(leonardo_driver) X(westerboer_driver) X(vaulter_driver) X(eye_driver)
X(b50_driver) X(levil_driver) X(zander_driver) X(c_probe_driver) X(condor_driver) X(condor3_driver)
X(flynet_driver) X(flymaster_f1_driver) X(ilec_driver) X(posigraph_driver) X(thermalexpress_driver) X(generic_driver)
#undef X
static const Drv drivers[] = {
  {"flarm", &flarm_driver}, {"eos", &lx_eos_driver}, {"flytec", &flytec_driver}, {"larus", &larus_driver},
  {"vega", &vega_driver}, {"openvario", &open_vario_driver}, {"ew", &ew_microrecorder_driver},
  {"xcvario", &xcv_driver}, {"bluefly", &bluefly_driver},
  {"altair", &altair_pro_driver}, {"xctracer", &xctracer_driver}, {"acd", &acd_driver},
  {"leonardo", &leonardo_driver}, {"westerboer", &westerboer_driver}, {"vaulter", &vaulter_driver},
  {"eye", &eye_driver}, {"b50", &b50_driver}, {"levil", &levil_driver}, {"zander", &zander_driver},
  {"cprobe", &c_probe_driver}, {"condor", &condor_driver}, {"condor3", &condor3_driver}, {"flynet", &flynet_driver},
  {"flymaster", &flymaster_f1_driver}, {"ilec", &ilec_driver}, {"posigraph", &posigraph_driver},
  {"thermalexpress", &thermalexpress_driver}, {"generic", &generic_driver},   // covh: Generic.cpp (leere AbstractDevice)
};

static double run_list(Device &parser, NMEAInfo &info, const std::vector<std::string> &sents, double base, bool show) {
  double c = base;
  for (size_t k = 0; k < sents.size(); k++) {
    c = base + (k + 1) * 1.25;
    info.clock = TimeStamp{FloatDuration{c}};
    bool r = parser.ParseNMEA(sents[k].c_str(), info);
    if (show) { out += r ? "R1 " : "R0 "; dump(info); }
  }
  return c;
}

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream in(line);
    std::string kat, l1, l2;
    in >> kat >> l1 >> l2;
    out.clear(); w8a_messages.clear();
    NMEAInfo info; fresh(info);
    const DeviceRegister *reg = nullptr;
    for (const Drv &d : drivers) if (kat == d.kat) reg = d.reg;
    if (!reg) { std::cout << "?\n"; continue; }
    DeviceConfig config; config.Clear();
    NullPort port1, port2;
    std::unique_ptr<Device> parser(reg->CreateOnPort(config, port1));
    auto s1 = split_list(l1);
    double last = run_list(*parser, info, s1, 0.0, true);
    for (double age : {7.0, 40.0, 400.0, 4000.0}) {
      NMEAInfo e = info;
      e.clock = TimeStamp{FloatDuration{last + age}};
      e.Expire();
      out += "E "; dump(e);
    }
    auto s2 = split_list(l2);
    if (!s2.empty()) {
      NMEAInfo i2; fresh(i2);
      std::unique_ptr<Device> p2(reg->CreateOnPort(config, port2));
      double last2 = run_list(*p2, i2, s2, 100.0, false);
      info.alive.Update(TimeStamp{FloatDuration{last}});
      i2.alive.Update(TimeStamp{FloatDuration{last2}});
      NMEAInfo c = info;
      c.Complement(i2);
      out += "C "; dump(c);
    }
    std::cout << out << "\n";
  }
}
