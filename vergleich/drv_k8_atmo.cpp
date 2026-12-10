// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber k8_atmo (C++-Referenz): Atmosphere (Druck, Luftdichte, Taupunkt, Temperatur, CuSonde-Folgen).
// Eine Zeile = ein Szenario, Operationen durch Leerzeichen, Argumente durch ':' (Hex; Doubles als Bitmuster).
#include "Atmosphere/AirDensity.hpp"
#include "Atmosphere/CuSonde.hpp"
#include "Atmosphere/DewPoint.hpp"
#include "Atmosphere/Pressure.hpp"
#include "Atmosphere/Temperature.hpp"
#include "NMEA/Info.hpp"
#include "NMEA/Derived.hpp"
#include <cstdio>
#include <cstdint>
#include <cstring>
#include <iostream>
#include <sstream>
#include <string>
#include <vector>
#include <cstdlib>

static std::string O;
static uint64_t X(const std::string &s) { return s.empty() ? 0 : std::strtoull(s.c_str(), nullptr, 16); }
static double H(const std::string &s) { uint64_t u = X(s); double d; std::memcpy(&d, &u, 8); return d; }
static void D(double d) { uint64_t u; std::memcpy(&u, &d, 8); char b[24]; std::snprintf(b, sizeof b, "%llx", (unsigned long long)u); O += b; }
static void U(uint64_t v) { char b[24]; std::snprintf(b, sizeof b, "%llx", (unsigned long long)v); O += b; }
static void SP() { O += ' '; }

static uint64_t fnv(uint64_t h, double d) { uint64_t u; std::memcpy(&u, &d, 8); for (int i = 0; i < 8; i++) { h ^= (u >> (8 * i)) & 0xff; h *= 1099511628211ULL; } return h; }

static void state(const CuSonde &s) {
  U(s.last_level); SP(); D(s.ground_height); SP(); D(s.thermal_height); SP(); D(s.cloud_base); SP(); D(s.max_ground_temperature.ToKelvin()); SP();
  uint64_t h = 1469598103934665603ULL; unsigned n = 0;
  for (const auto &l : s.cslevels) {
    h = fnv(h, l.has_data); h = fnv(h, l.has_dewpoint);
    h = fnv(h, l.air_temperature.ToKelvin()); h = fnv(h, l.dewpoint.ToKelvin()); h = fnv(h, l.dry_temperature.ToKelvin());
    h = fnv(h, l.thermal_index.ToKelvin()); h = fnv(h, l.thermal_height); h = fnv(h, l.cloud_base);
    if (l.has_data) n++;
  }
  U(n); SP(); U(h);
}

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    O.clear();
    std::istringstream is(line); std::string opfull;
    CuSonde *cs = nullptr;
    while (is >> opfull) {
      std::vector<std::string> a; std::string op;
      { std::vector<std::string> parts; size_t s0 = 0, q; while ((q = opfull.find(':', s0)) != std::string::npos) { parts.push_back(opfull.substr(s0, q - s0)); s0 = q + 1; } parts.push_back(opfull.substr(s0)); op = parts[0]; a.assign(parts.begin() + 1, parts.end()); }
      auto arg = [&](size_t i) -> std::string { return i < a.size() ? a[i] : std::string(); };
      if (op == "pr") {   // Druck: qnh ps alt
        auto qnh = AtmosphericPressure::HectoPascal(H(arg(0))); auto ps = AtmosphericPressure::HectoPascal(H(arg(1))); double alt = H(arg(2));
        D(qnh.GetPascal()); SP(); D(qnh.GetHectoPascal()); SP(); D(AtmosphericPressure::Pascal(H(arg(1))).GetHectoPascal());
        SP(); D(qnh.QNHAltitudeToStaticPressure(alt).GetHectoPascal());
        SP(); D(qnh.StaticPressureToQNHAltitude(ps));
        SP(); D(qnh.PressureAltitudeToQNHAltitude(alt));
        SP(); D(qnh.QNHAltitudeToPressureAltitude(alt));
        SP(); D(AtmosphericPressure::StaticPressureToPressureAltitude(ps));
        SP(); D(AtmosphericPressure::PressureAltitudeToStaticPressure(alt).GetHectoPascal());
        SP(); D(AtmosphericPressure::FindQNHFromPressure(ps, alt).GetHectoPascal());
        SP(); D((qnh + ps).GetHectoPascal()); SP(); D((qnh - ps).GetHectoPascal());
        SP(); U(qnh.IsPlausible()); U(qnh.IsPositive()); U(qnh < ps); U(qnh == ps); U(qnh > ps); U(qnh <= ps); U(qnh >= ps);
        SP(); U(AtmosphericPressure::Zero().IsPlausible()); U(AtmosphericPressure::Standard().IsPlausible());
        SP(); D(AtmosphericPressure::Zero().GetHectoPascal());
      } else if (op == "ad") {
        double alt = H(arg(0)); D(AirDensity(alt)); SP(); D(AirDensityRatio(alt));
      } else if (op == "dp") {
        D(CalculateDewPoint(Temperature::FromKelvin(H(arg(0))), H(arg(1))).ToKelvin());
      } else if (op == "tp") {
        double v = H(arg(0)), w = H(arg(1));
        auto t = Temperature::FromKelvin(v), u = Temperature::FromCelsius(w);
        D(t.ToCelsius()); SP(); D(u.ToKelvin()); SP(); D(t.Absolute().ToKelvin()); SP(); D((t + u).ToKelvin()); SP(); D((t - u).ToKelvin());
        SP(); D((-t).ToKelvin()); SP(); D((t * w).ToKelvin()); SP(); D((t / w).ToKelvin()); SP(); D(KelvinToCelsius(v)); SP(); D(CelsiusToKelvin(w));
        SP(); U(t < u); U(t == u); U(t > u); U(t <= u); U(t >= u);
        Temperature m = t; m += u; SP(); D(m.ToKelvin()); m -= u; SP(); D(m.ToKelvin()); m *= w; SP(); D(m.ToKelvin()); m /= w; SP(); D(m.ToKelvin());
        SP(); D(Temperature::FromNative(v).ToNative());
      } else if (op == "cn") {
        cs = (CuSonde *)std::calloc(1, sizeof(CuSonde)); cs->Reset(); state(*cs);
      } else if (op == "cr") { cs->Reset(); state(*cs);
      } else if (op == "cm") {   // Messung: alt agl temp hum flying tavail havail
        NMEAInfo basic; std::memset((void *)&basic, 0, sizeof basic); DerivedInfo calc; std::memset((void *)&calc, 0, sizeof calc);
        basic.pressure_altitude_available.Clear(); basic.baro_altitude_available.Clear(); basic.gps_altitude_available.Clear();
        double alt = H(arg(0)); basic.temperature_available = X(arg(5)); basic.temperature = Temperature::FromKelvin(H(arg(2)));
        basic.humidity_available = X(arg(6)); basic.humidity = H(arg(3)); calc.flight.flying = X(arg(4)); calc.altitude_agl = H(arg(1));
        if (X(arg(7)) == 0) { basic.pressure_altitude_available.Update(TimeStamp{FloatDuration{1}}); basic.pressure_altitude = alt; }
        cs->UpdateMeasurements(basic, calc); state(*cs);
      } else if (op == "cf") { cs->SetForecastTemperature(Temperature::FromKelvin(H(arg(0)))); state(*cs);
      } else if (op == "cu") {   // Ebene direkt: level t hum valid hagl
        unsigned lv = X(arg(0)); auto &l = cs->cslevels[lv];
        l.UpdateTemps(X(arg(3)), H(arg(2)), Temperature::FromKelvin(H(arg(1)))); l.UpdateThermalIndex(H(arg(4)), cs->max_ground_temperature); state(*cs);
      } else if (op == "ct") { cs->FindThermalHeight((unsigned short)X(arg(0))); state(*cs);
      } else if (op == "cb") { cs->FindCloudBase((unsigned short)X(arg(0))); state(*cs);
      } else if (op == "cg") { cs->ground_height = H(arg(0)); state(*cs);
      } else O += '?';
      O += ' ';
    }
    std::cout << O << "\n";
  }
}
