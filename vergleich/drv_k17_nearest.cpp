// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber k17_nearest: ORIGINAL Airspace/NearestAirspace.cpp (+ ActivePredicate.cpp, ProtectedAirspaceWarningManager.cpp) direkt eingebunden.
// Gegenstueck: computer/src/bin/drv_k17_nearest.rs. Eine Eingabezeile = ein Fall, Gleitkommazahlen als 16-stellige Hex-Strings der Bits.
// Zeile: mode(0 horizontal, 1 vertikal) qnh_hpa act_code optimise nas {Luftraum}* warn [cfg ack*] loc_av lon lat baro_av gps_av nav_alt agl
//   Luftraum: 0 lon lat r | 1 convex n (lon lat)* ; dann name cls typ base(ref alt fl agl) top(ref alt fl agl) days
//   warn: 0 = kein Warnmanager; 1 cfg = wt ack margin bits(Klassen) nack idx*
// Ausgabe: "0" (nicht definiert) oder "1 <id> <Abstand>"
#include <algorithm>
#include <cassert>
#include <cmath>
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <iostream>
#include <map>
#include <memory>
#include <sstream>
#include <string>
#include <vector>
#include "Engine/Airspace/Airspaces.hpp"
#include "Engine/Airspace/AbstractAirspace.hpp"
#include "Engine/Airspace/AirspaceCircle.hpp"
#include "Engine/Airspace/AirspacePolygon.hpp"
#include "Engine/Airspace/AirspaceWarningManager.hpp"
#include "Engine/Airspace/AirspaceWarningConfig.hpp"
#include "Engine/Airspace/Predicate/AirspacePredicateHeightRange.hpp"
#include "Engine/Airspace/Predicate/OutsideAirspacePredicate.hpp"
#include "Engine/Airspace/Minimum.hpp"
#include "Atmosphere/Pressure.hpp"
#include "NMEA/MoreData.hpp"
#include "NMEA/Derived.hpp"
#include "Airspace/ProtectedAirspaceWarningManager.cpp"
#include "Airspace/ActivePredicate.cpp"
#include "Airspace/NearestAirspace.cpp"

static void D(double x) { uint64_t u; std::memcpy(&u, &x, 8); std::printf("%016llx", (unsigned long long)u); }
static double H(const std::string &s) { uint64_t u = std::stoull(s, nullptr, 16); double x; std::memcpy(&x, &u, 8); return x; }
static std::vector<std::string> t;
static size_t ti = 0;
static double N() { return H(t[ti++]); }
static int I() { return std::stoi(t[ti++]); }
static std::string S() { return t[ti++]; }
static GeoPoint GP() { double lon = N(); double lat = N(); return GeoPoint(Angle::Native(lon), Angle::Native(lat)); }
static AirspaceAltitude ALT() {
  AirspaceAltitude a;
  a.reference = (AltitudeReference)I();
  a.altitude = N();
  a.flight_level = N();
  a.altitude_above_terrain = N();
  return a;
}
static AirspaceActivity ACT(int code) {
  AirspaceActivity a;
  if (code == 100) a.SetWeekdays();
  else if (code == 101) a.SetWeekend();
  else a = AirspaceActivity((int8_t)code);
  return a;
}

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream is(line);
    std::string a;
    t.clear(); ti = 0;
    while (is >> a) t.push_back(a);
    if (t.empty()) continue;
    int mode = I();
    double qnh = N();
    int act = I();
    int opt = I();
    int nas = I();
    Airspaces as;
    std::vector<AirspacePtr> pool;
    std::map<const AbstractAirspace *, int> idof;
    for (int k = 0; k < nas; ++k) {
      int kind = I();
      AirspacePtr p;
      if (kind == 0) {
        GeoPoint loc = GP(); double r = N();
        p = std::make_shared<AirspaceCircle>(loc, r);
      } else {
        int convex = I(); int n = I();
        std::vector<GeoPoint> pts;
        for (int q = 0; q < n; ++q) pts.push_back(GP());
        auto pg = std::make_shared<AirspacePolygon>(pts);
        if (convex) pg->MakeConvex();
        p = pg;
      }
      std::string name = S(); int cls = I(); int typ = I();
      AirspaceAltitude b = ALT(); AirspaceAltitude tp = ALT();
      int days = I();
      p->SetProperties(std::move(name), (AirspaceClass)cls, (AirspaceClass)typ, b, tp);
      p->SetDays(ACT(days));
      pool.push_back(p);
      idof[p.get()] = k;
      as.Add(p);
    }
    if (opt) as.Optimise();
    as.SetFlightLevels(AtmosphericPressure::HectoPascal(qnh));
    as.SetActivity(ACT(act));
    int warn = I();
    AirspaceWarningConfig cfg{};
    std::vector<int> acks;
    if (warn) {
      cfg.warning_time = std::chrono::duration<unsigned>((unsigned)std::stoul(S()));
      cfg.acknowledgement_time = std::chrono::duration<unsigned>((unsigned)std::stoul(S()));
      cfg.altitude_warning_margin = (unsigned)std::stoul(S());
      std::string bits = S();
      for (unsigned k = 0; k < AIRSPACECLASSCOUNT; ++k) cfg.class_warnings[k] = bits[k] == '1';
      int na = I();
      for (int k = 0; k < na; ++k) acks.push_back(I());
    }
    // Ausserhalb des Vertrags: bei zu dichten Bezugspunkten wird die Flat-Projektion ungueltig (Skala 0, assert/uninitialisiert im Original) - nicht vergleichbar
    if (!as.IsEmpty() && !as.GetProjection().IsValid()) { std::printf("I\n"); continue; }
    MoreData basic; basic.Reset();
    DerivedInfo calc; calc.Reset();
    int loc_av = I();
    GeoPoint loc = GP();
    int baro_av = I(), gps_av = I();
    double nav_alt = N(), agl = N();
    basic.location = loc;
    if (loc_av) basic.location_available.Update(TimeStamp{FloatDuration{1}});
    if (baro_av) basic.baro_altitude_available.Update(TimeStamp{FloatDuration{1}});
    if (gps_av) basic.gps_altitude_available.Update(TimeStamp{FloatDuration{1}});
    basic.nav_altitude = nav_alt;
    calc.altitude_agl = agl;
    std::unique_ptr<AirspaceWarningManager> mgr;
    std::unique_ptr<ProtectedAirspaceWarningManager> pm;
    if (warn) {
      mgr = std::make_unique<AirspaceWarningManager>(cfg, as);
      for (int k : acks) if (k >= 0 && k < (int)pool.size()) mgr->AcknowledgeDay(pool[k], true);
      pm = std::make_unique<ProtectedAirspaceWarningManager>(*mgr);
    }
    NearestAirspace r = mode == 0 ? NearestAirspace::FindHorizontal(basic, pm.get(), as)
                                  : NearestAirspace::FindVertical(basic, calc, pm.get(), as);
    if (!r.IsDefined()) std::printf("0\n");
    else { std::printf("1 %d ", idof.at(r.airspace)); D(r.distance); std::printf("\n"); }
  }
  return 0;
}
