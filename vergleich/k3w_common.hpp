// Welle k3 (wiedergabe): gemeinsamer Kopf der Referenz-Treiber drv_k3_replay / drv_k3_demo.
// Bindet die ORIGINAL-Quellen src/Replay/*.cpp direkt ein; Umgebung (Uhr, Timer, Blackboard, Logger,
// ProtectedTaskManager, Interface, FileLineReader) kommt aus ref/k3_stub.
#pragma once
#include <algorithm>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <iostream>
#include <memory>
#include <new>
#include <sstream>
#include <string>
#include <vector>

#include "Math/Angle.hpp"
#include "Geo/GeoPoint.hpp"
#include "Geo/GeoVector.hpp"
#include "NMEA/Info.hpp"
#include "NMEA/Validity.hpp"
#include "Navigation/Aircraft.hpp"
#include "time/FloatDuration.hxx"
#include "time/Stamp.hpp"
#include "Device/Config.hpp"
#include "Device/Register.hpp"
#include "Device/Driver.hpp"

std::int64_t k3_fake_now_ns = 1000000000;   /* muss > 0 sein (PeriodClock::IsDefined) */
std::int64_t k3_sched_ns = -2;
std::string k3_file_content;

/* Das Original ruft rand() (TaskAutoPilot::GetHeadingDeviation); plattformabhaengig, darum feste Folge wie in drv_engine_task. */
static uint64_t rand_state = 1;
extern "C" int rand(void) {
  rand_state = (rand_state * 1103515245ULL + 12345ULL) & 0x7fffffffULL;
  return (int)(rand_state >> 16);
}

static void D(double x) { uint64_t u; std::memcpy(&u, &x, 8); std::printf("%016llx", (unsigned long long)u); }
static void SP() { std::printf(" "); }
static void U(unsigned long long v) { std::printf("%llu", v); }
static void S(long long v) { std::printf("%lld", v); }
static void B(bool v) { std::printf("%d", v ? 1 : 0); }
static double H(const std::string &s) { uint64_t u = std::stoull(s, nullptr, 16); double x; std::memcpy(&x, &u, 8); return x; }
static std::string unhex(const std::string &h) {
  std::string o;
  if (h == "-") return o;
  for (size_t i = 0; i + 1 < h.size(); i += 2) o += (char)std::stoi(h.substr(i, 2), nullptr, 16);
  return o;
}
static std::vector<std::string> tk;
static size_t ti = 0;
static double N() { return H(tk[ti++]); }
static Angle AN() { return Angle::Native(N()); }
static long long LL() { return std::stoll(tk[ti++]); }
static unsigned UIN() { return (unsigned)std::stoul(tk[ti++]); }
static bool IB() { return LL() != 0; }
static GeoPoint GP() { return GeoPoint(AN(), AN()); }
static void PR(const GeoPoint &p) { D(p.longitude.Native()); SP(); D(p.latitude.Native()); }
static void DV(const Validity &v) { U((unsigned long long)v.last.count()); }
static void DT(TimeStamp t) { D(t.ToDuration().count()); }

/* k3f (07.12.2026): Heap wie die Treiberregel "jedes Objekt in definiertem Zustand" (AGENTS.md): jedes ::new liefert genullten Speicher.
   Grund: Das Original liest unbelegten Speicher. TaskAutoPilot.cpp:205 prueft `stat.solution_remaining.v_opt > 0` im ersten Schritt, bevor
   je eine Loesung berechnet wurde (GlideResult.hpp:46 v_opt ohne Anfangswert, GlideResult.hpp:131 `GlideResult() = default`,
   GlideResult::Reset :284 setzt nur validity); die Statistik liegt im per `new` angelegten OrderedTask. Lokal (frische Seiten) 0, auf
   GitHub macos-15 Heap-Reste (0x0000001a00000007) -> true_airspeed ~0, Kurs pi: eine Abweichung in k3_demo. Rust startet mit v_opt 0.0. */
static void *k3_zero_alloc(std::size_t n) { void *p = std::calloc(n ? n : 1, 1); if (!p) throw std::bad_alloc(); return p; }
void *operator new(std::size_t n) { return k3_zero_alloc(n); }
void *operator new[](std::size_t n) { return k3_zero_alloc(n); }
void operator delete(void *p) noexcept { std::free(p); }
void operator delete[](void *p) noexcept { std::free(p); }
void operator delete(void *p, std::size_t) noexcept { std::free(p); }
void operator delete[](void *p, std::size_t) noexcept { std::free(p); }

template <class T> static T *zeroed() {
  void *p = ::operator new(sizeof(T)); std::memset(p, 0, sizeof(T)); return new (p) T();
}

/* Auswahl der Geraeteeinstellung fuer NmeaReplay (Device/Register.cpp ist nicht in libref) */
#define X(n) extern const struct DeviceRegister n;
X(flarm_driver) X(leonardo_driver) X(generic_driver)
#undef X
static const DeviceRegister k3_none_driver = {};
const DeviceRegister *FindDriverByName(const char *name) {
  const std::string n = name ? name : "";
  if (n == "flarm") return &flarm_driver;
  if (n == "leonardo") return &leonardo_driver;
  if (n == "generic") return &generic_driver;
  return &k3_none_driver;
}

/* NMEAInfo-Auszug (alles, was die Replay-Quellen setzen, und was der NMEA-Parser dazu liefert) */
static void DI(const NMEAInfo &i) {
  /* NMEAInfo::Reset() setzt clock auf steady_clock::now() (nicht reproduzierbar): clock nur ausgeben, wenn alive gesetzt (= von der Wiedergabe geschrieben) */
  if (i.alive.IsValid()) DT(i.clock); else DT(TimeStamp{FloatDuration{0}});
  SP(); DV(i.alive); SP();
  B(i.gps.real); B(i.gps.replay); B(i.gps.simulator); SP();
  U((unsigned)i.gps.fix_quality); SP(); DV(i.gps.fix_quality_available); SP();
  S(i.gps.satellites_used); SP(); DV(i.gps.satellites_used_available); SP();
  DV(i.location_available); SP(); PR(i.location); SP();
  DV(i.track_available); SP(); D(i.track.Native()); SP();
  DV(i.ground_speed_available); SP(); D(i.ground_speed); SP();
  DV(i.airspeed_available); SP(); D(i.true_airspeed); SP(); D(i.indicated_airspeed); SP(); B(i.airspeed_real); SP();
  DV(i.gps_altitude_available); SP(); D(i.gps_altitude); SP();
  DV(i.baro_altitude_available); SP(); D(i.baro_altitude); SP();
  DV(i.pressure_altitude_available); SP(); D(i.pressure_altitude); SP();
  DV(i.time_available); SP(); DT(i.time); SP();
  U(i.date_time_utc.year); SP(); U(i.date_time_utc.month); SP(); U(i.date_time_utc.day); SP();
  U(i.date_time_utc.hour); SP(); U(i.date_time_utc.minute); SP(); U(i.date_time_utc.second); SP();
  DV(i.engine_noise_level_available); SP(); U(i.engine_noise_level); SP();
  DV(i.engine.revolutions_per_second_available); SP(); D((double)i.engine.revolutions_per_second); SP();
  DV(i.total_energy_vario_available); SP(); D(i.total_energy_vario); SP();
  DV(i.netto_vario_available); SP(); D(i.netto_vario); SP();
  DV(i.noncomp_vario_available); SP(); D(i.noncomp_vario);
}

/* AircraftState-Auszug */
static void DA(const AircraftState &s) {
  DT(s.time); SP(); PR(s.location); SP(); D(s.altitude); SP(); D(s.ground_speed); SP();
  D(s.true_airspeed); SP(); D(s.vario); SP(); D(s.track.Native()); SP();
  D(s.wind.norm); SP(); D(s.wind.bearing.Native()); SP(); B(s.flying); SP(); D(s.g_load);
}

static std::string read_hex_line_tokens(const std::string &line) {
  tk.clear(); ti = 0;
  std::istringstream is(line);
  std::string a;
  while (is >> a) tk.push_back(a);
  return tk.empty() ? std::string() : tk[0];
}
