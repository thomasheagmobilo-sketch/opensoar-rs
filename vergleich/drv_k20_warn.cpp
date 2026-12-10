// Referenz-Treiber (Welle k20, Modul k20_warn): ORIGINAL Airspace/ProtectedAirspaceWarningManager.cpp und
// Airspace/AirspaceWarningCopy.hpp (per #include) auf einem AirspaceWarningManager des Originals.
// Zeile: warn <wcfg: warn_s rep ack_s margin bits> <ptg> <ptf> <polar: inv mc bugs ballast> <s0: lon lat alt agl wbf t gs trk vario>
//        <nas> {id lon lat radius cls days base top}* <nops> { op args }*     (Gleitkommazahlen Hex der Bits)
// Ops: u <FS> circ dt | ack id | ackw id set | acki id set | ackd id set | acka | clear | rst <FS> | act tag | top | gad id | pol <polar>
#include <algorithm>
#include <array>
#include <cassert>
#include <chrono>
#include <cmath>
#include <compare>
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <functional>
#include <iostream>
#include <iterator>
#include <limits>
#include <map>
#include <memory>
#include <optional>
#include <queue>
#include <sstream>
#include <span>
#include <stdexcept>
#include <string>
#include <type_traits>
#include <utility>
#include <vector>
#include <boost/geometry/geometry.hpp>
#include <boost/geometry/index/rtree.hpp>
#include <boost/geometry/index/predicates.hpp>
#include "Engine/Airspace/Airspaces.hpp"
#include "Engine/Airspace/AbstractAirspace.hpp"
#include "Engine/Airspace/AirspaceCircle.hpp"
#include "Engine/Airspace/AirspaceActivity.hpp"
#include "Engine/GlideSolvers/GlidePolar.hpp"
#include "Engine/Navigation/Aircraft.hpp"
#include "Atmosphere/Pressure.hpp"
#include "Geo/GeoPoint.hpp"
#include "Math/Angle.hpp"
#include "time/FloatDuration.hxx"
#include "Engine/Airspace/AirspaceWarningManager.hpp"
#include "Engine/Airspace/AirspaceWarning.hpp"
#include "Engine/Airspace/AirspaceWarningConfig.hpp"
#include "Engine/Task/Stats/TaskStats.hpp"
#include "Engine/Task/Stats/ElementStat.hpp"
#include "Airspace/ProtectedAirspaceWarningManager.cpp"
#include "Airspace/AirspaceWarningCopy.hpp"

static void D(double x) {
  uint64_t u;
  std::memcpy(&u, &x, 8);
  std::printf("%016llx", (unsigned long long)u);
}
static double H(const std::string &s) {
  uint64_t u = std::stoull(s, nullptr, 16);
  double x;
  std::memcpy(&x, &u, 8);
  return x;
}
static std::vector<std::string> t;
static size_t ti = 0;
static double N() { return H(t[ti++]); }
static int I() { return std::stoi(t[ti++]); }
static std::string S() { return t[ti++]; }
static void SP() { std::printf(" "); }
static void PI(long v) { std::printf("%ld", v); }
static void B(bool v) { std::printf("%d", v ? 1 : 0); }

static GeoPoint GP() {
  double lon = N();
  double lat = N();
  return GeoPoint(Angle::Native(lon), Angle::Native(lat));
}
static AircraftState FS() {
  AircraftState s{};
  s.location = GP();
  s.altitude = N();
  s.altitude_agl = N();
  s.working_band_fraction = N();
  s.time = TimeStamp{FloatDuration{N()}};
  s.ground_speed = N();
  s.track = Angle::Native(N());
  s.vario = N();
  return s;
}
static GlidePolar WPOLAR() {
  int inv = I();
  double mc = N(), bugs = N(), ballast = N();
  GlidePolar p(0, bugs, ballast);
  p.SetMC(mc);
  if (inv) p = GlidePolar::Invalid();
  return p;
}
static AirspaceWarningConfig WCFG() {
  AirspaceWarningConfig c{};
  c.warning_time = std::chrono::duration<unsigned>((unsigned)std::stoul(S()));
  c.repetitive_sound = I() != 0;
  c.acknowledgement_time = std::chrono::duration<unsigned>((unsigned)std::stoul(S()));
  c.altitude_warning_margin = (unsigned)std::stoul(S());
  std::string bits = S();
  for (unsigned k = 0; k < AIRSPACECLASSCOUNT; ++k) c.class_warnings[k] = bits[k] == '1';
  return c;
}

static AirspaceActivity ACT(int code) {
  AirspaceActivity a;
  if (code == 100) a.SetWeekdays();
  else if (code == 101) a.SetWeekend();
  else a = AirspaceActivity((int8_t)code);
  return a;
}


static std::map<int, AirspacePtr> pool;
static std::map<const AbstractAirspace *, int> idof;

static void Snap(AirspaceWarningManager &m, bool changed, Serial s0) {
  ProtectedAirspaceWarningManager prot(m);
  AirspaceWarningCopy copy;
  copy.Visit(prot);
  std::printf("%d %d %d %u", (int)changed, (int)(s0 != m.GetSerial()), (int)prot.IsEmpty(), (unsigned)copy.GetSerial().value);
  std::printf(" L%zu", copy.GetLocations().size());
  for (const auto &l : copy.GetLocations()) { std::printf(" "); D(l.longitude.Native()); std::printf(","); D(l.latitude.Native()); }
  std::printf(" ;");
  for (const auto &kv : pool) {
    const AbstractAirspace &a = *kv.second;
    std::printf(" %d%d%d%d", (int)copy.HasWarning(a), (int)copy.IsAcked(a), (int)copy.IsInside(a), (int)prot.GetAckDay(a));
  }
  std::printf(" ; T ");
  if (auto top = prot.GetTopWarning()) {
    std::printf("%d:%d:%d:%d", idof.at(&top->GetAirspace()), (int)top->GetWarningState(), (int)top->IsAckExpired(), (int)top->GetAckDay());
  } else std::printf("-");
}

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream is(line);
    std::string a;
    t.clear(); ti = 0;
    while (is >> a) t.push_back(a);
    if (t.empty()) { std::printf("\n"); continue; }
    ti = 1;
    if (t[0] != "warn") { std::printf("?\n"); continue; }
    pool.clear(); idof.clear();
    AirspaceWarningConfig cfg = WCFG();
    double ptg = N(), ptf = N();
    GlidePolar pol = WPOLAR();
    AircraftState s0st = FS();
    Airspaces as_;
    int nas = I();
    for (int k = 0; k < nas; ++k) {
      int id = I();
      GeoPoint loc = GP();
      double r = N();
      int cls = I();
      int days = I();
      AirspaceAltitude b, tp;
      b.reference = AltitudeReference::MSL; b.altitude = N(); b.flight_level = 0; b.altitude_above_terrain = 0;
      tp.reference = AltitudeReference::MSL; tp.altitude = N(); tp.flight_level = 0; tp.altitude_above_terrain = 0;
      auto p = std::make_shared<AirspaceCircle>(loc, r);
      p->SetProperties(std::string(), (AirspaceClass)cls, (AirspaceClass)cls, b, tp);
      p->SetDays(ACT(days));
      pool[id] = p; idof[p.get()] = id;
      as_.Add(p);
    }
    as_.Optimise();
    as_.SetFlightLevels(AtmosphericPressure::HectoPascal(1013.25));
    int nops = I();
    TaskStats noTs{};
    AirspaceWarningManager m(cfg, as_);
    m.SetPredictionTimeGlide(FloatDuration{ptg});
    m.SetPredictionTimeFilter(FloatDuration{ptf});
    m.Reset(s0st);
    for (int k = 0; k < nops; ++k) {
      std::string op = S();
      Serial sb = m.GetSerial();
      bool changed = false;
      std::printf("%s| %s ", k ? " " : "", op.c_str());
      ProtectedAirspaceWarningManager prot(m);
      if (op == "u") {
        AircraftState st = FS();
        bool circ = I() != 0;
        unsigned dt = (unsigned)std::stoul(S());
        changed = m.Update(st, pol, noTs, circ, std::chrono::duration<unsigned>(dt));
      } else if (op == "ack") prot.Acknowledge(pool.at(I()));
      else if (op == "ackw") { int id = I(); prot.AcknowledgeWarning(pool.at(id), I() != 0); }
      else if (op == "acki") { int id = I(); prot.AcknowledgeInside(pool.at(id), I() != 0); }
      else if (op == "ackd") { int id = I(); prot.AcknowledgeDay(pool.at(id), I() != 0); }
      else if (op == "acka") prot.AcknowledgeAll();
      else if (op == "clear") prot.Clear();
      else if (op == "rst") m.Reset(FS());
      else if (op == "act") as_.SetActivity(ACT(I()));
      else if (op == "pol") pol = WPOLAR();
      else if (op == "gad") std::printf("%d ", (int)prot.GetAckDay(*pool.at(I())));
      Snap(m, changed, sb);
    }
    std::printf("\n");
  }
}
