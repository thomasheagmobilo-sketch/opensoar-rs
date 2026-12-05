// Gemeinsame Hilfen der k1-Treiber (Computer-Rechner, zustandsbehaftet). Spiegel: computer/src/bin/k1_gemein.rs
// Eingabe: eine Zeile = ein Fall: TYP, Kopf (je Modul), Schrittzahl, Schritte.
// Schritt: 19 Hex-Doubles (c[0..19]) + Flags f + 8 Hex-Doubles (e[0..8]) + Flags f2.
//   c: 0 time 1 clock 2 lat 3 lon 4 gps_alt 5 baro_alt 6 te_vario 7 netto 8 brutto 9 ground_speed 10 track
//      11 tas 12 ias 13 heading 14 bank 15 static_pressure_hPa 16 temperature_K 17 humidity 18 nav_altitude
//   f (Verfuegbarkeits-Bits): 0 time 1 location 2 gps_alt 3 baro_alt 4 ground_speed 5 track 6 airspeed
//      7 heading 8 bank 9 te_vario 10 netto 11 static_pressure 12 temperature 13 humidity 14 brutto
//      15 gps_vario 16 noncomp 17 airspeed_real 18 baro_alt_weak
#pragma once
#include <cstdint>
#include <cstring>
#include <cstdio>
#include <cstdlib>
#include <string>
#include <sstream>
#include <iostream>
#include <vector>
#include "NMEA/MoreData.hpp"
#include "NMEA/Derived.hpp"
#include "Computer/Settings.hpp"
#include "Geo/GeoPoint.hpp"
#include "Math/Angle.hpp"

static double k1_h2d(const std::string &s) {
  if (s == "nan") return std::nan("");
  uint64_t u = std::stoull(s, nullptr, 16);
  double d; std::memcpy(&d, &u, 8); return d;
}
static void k1_d(std::string &o, double d) {
  if (d != d) { o += " nan"; return; }
  uint64_t u; std::memcpy(&u, &d, 8);
  char b[24]; std::snprintf(b, sizeof b, " %016llx", (unsigned long long)u); o += b;
}
static void k1_i(std::string &o, long long v) { o += " " + std::to_string(v); }
static void k1_loc(std::string &o, const GeoPoint &g) { k1_d(o, g.longitude.Native()); k1_d(o, g.latitude.Native()); }
static void k1_ang(std::string &o, Angle a) { k1_d(o, a.Native()); }
static void k1_ts(std::string &o, TimeStamp t) { k1_d(o, t.ToDuration().count()); }
static void k1_val(std::string &o, const Validity &v) { k1_i(o, (long long)v.ToInteger()); }
static uint64_t k1_mix(uint64_t h, double d) { uint64_t u; std::memcpy(&u, &d, 8); return (h ^ u) * 1099511628211ULL + 0x9e3779b97f4a7c15ULL; }

struct K1Step { double c[19]; unsigned f; double e[8]; unsigned f2; };

static bool k1_read_step(std::istream &in, K1Step &s) {
  std::string t;
  for (int i = 0; i < 19; i++) { if (!(in >> t)) return false; s.c[i] = k1_h2d(t); }
  if (!(in >> s.f)) return false;
  for (int i = 0; i < 8; i++) { if (!(in >> t)) return false; s.e[i] = k1_h2d(t); }
  return (bool)(in >> s.f2);
}

static GeoPoint k1_geo(double lat_deg, double lon_deg) {
  return GeoPoint(Angle::Degrees(lon_deg), Angle::Degrees(lat_deg));
}

/** wendet einen Schritt auf basic an (Validity-Update mit basic.clock, sonst Clear) */
static void k1_apply(MoreData &b, const K1Step &s) {
  b.clock = TimeStamp(FloatDuration(s.c[1]));
  auto V = [&](Validity &v, int bit) { if ((s.f >> bit) & 1) v.Update(b.clock); else v.Clear(); };
  b.time = TimeStamp(FloatDuration(s.c[0])); V(b.time_available, 0);
  b.location = k1_geo(s.c[2], s.c[3]); V(b.location_available, 1);
  b.gps_altitude = s.c[4]; V(b.gps_altitude_available, 2);
  b.baro_altitude = s.c[5]; V(b.baro_altitude_available, 3);
  b.ground_speed = s.c[9]; V(b.ground_speed_available, 4);
  b.track = Angle::Degrees(s.c[10]); V(b.track_available, 5);
  b.true_airspeed = s.c[11]; b.indicated_airspeed = s.c[12]; V(b.airspeed_available, 6);
  b.attitude.heading = Angle::Degrees(s.c[13]); V(b.attitude.heading_available, 7);
  b.attitude.bank_angle = Angle::Degrees(s.c[14]); V(b.attitude.bank_angle_available, 8);
  b.total_energy_vario = s.c[6]; V(b.total_energy_vario_available, 9);
  b.netto_vario = s.c[7]; V(b.netto_vario_available, 10);
  b.static_pressure = AtmosphericPressure::HectoPascal(s.c[15]); V(b.static_pressure_available, 11);
  b.temperature = Temperature::FromKelvin(s.c[16]); b.temperature_available = (s.f >> 12) & 1;
  b.humidity = s.c[17]; b.humidity_available = (s.f >> 13) & 1;
  b.brutto_vario = s.c[8]; V(b.brutto_vario_available, 14);
  V(b.gps_vario_available, 15);
  b.nav_altitude = s.c[18];
  b.airspeed_real = (s.f >> 17) & 1;
  b.baro_altitude_weak = (s.f >> 18) & 1;
}
