// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber k5_flarm: ruft das ORIGINAL-C++ aus src/FLARM (Id, Traffic, List, Error, Calculations, Computer, Details,
// Friends, NameDatabase, NameFile, TrafficDatabases, FlarmNetDatabase) und Profile/FlarmProfile.
// Eingabe je Zeile: ein Szenario = Operationen durch Leerzeichen getrennt, Argumente durch ':' getrennt, alle als
// Hex (Byteketten: Hex der Bytes, leer = leere Kette; Zahlen: Hex; double: Hex der IEEE-Bits). Frischer Zustand je Zeile.
// Ausgabe je Zeile: Ergebnisse der Operationen, durch ' ' getrennt.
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
#include <stdexcept>
#include "FLARM/Data.hpp"
#include "FLARM/Computer.hpp"
#include "FLARM/Calculations.hpp"
#include "FLARM/Details.hpp"
#include "FLARM/Friends.hpp"
#include "FLARM/Global.hpp"
#include "FLARM/TrafficDatabases.hpp"
#include "FLARM/NameFile.hpp"
#include "FLARM/Error.hpp"
#include "FLARM/Id.hpp"
#include "FLARM/FlarmNetRecord.hpp"
#include "FLARM/FlarmNetReader.hpp"
#include "NMEA/Info.hpp"
#include "Profile/FlarmProfile.hpp"
#include "Profile/Map.hpp"
#include "system/Path.hpp"
#include "io/BufferedReader.hxx"
#include "io/BufferedOutputStream.hxx"
#include "io/MemoryReader.hxx"
#include "io/StringOutputStream.hxx"

static std::string out;
static void U(uint64_t x) { char b[24]; std::snprintf(b, sizeof b, "%llx ", (unsigned long long)x); out += b; }
static void D(double d) { uint64_t u; std::memcpy(&u, &d, 8); U(u); }
static void A(const Angle &a) { D(a.Native()); }
static void S(const char *s) { out += 's'; char b[4]; for (; *s; ++s) { std::snprintf(b, sizeof b, "%02x", (unsigned char)*s); out += b; } out += ' '; }
static void Sv(const std::string &s) { S(s.c_str()); }
template <class T> static uint64_t raw(const T &x) { static_assert(sizeof(T) <= 8); uint64_t r = 0; std::memcpy(&r, &x, sizeof(T)); return r; }
template <class T> static T unraw(uint64_t v) { T x; std::memcpy(&x, &v, sizeof(T)); return x; }

static std::string unhex(const std::string &s) {
  std::string r;
  for (size_t i = 0; i + 2 <= s.size(); i += 2) r.push_back((char)std::stoi(s.substr(i, 2), nullptr, 16));
  return r;
}
static uint64_t hu(const std::string &s) { return s.empty() ? 0 : std::stoull(s, nullptr, 16); }
static double hd(const std::string &s) { uint64_t u = hu(s); double d; std::memcpy(&d, &u, 8); return d; }
static std::vector<std::string> splitc(const std::string &s, char c) {
  std::vector<std::string> v; size_t p = 0;
  while (true) { size_t q = s.find(c, p); v.push_back(s.substr(p, q == std::string::npos ? std::string::npos : q - p)); if (q == std::string::npos) break; p = q + 1; }
  return v;
}

static FlarmData cur, lastd;
static std::unique_ptr<TrafficDatabases> dbs;
static std::unique_ptr<FlarmComputer> comp;
static std::unique_ptr<FlarmCalculations> calc;
static std::unique_ptr<ProfileMap> pm;
static NMEAInfo basic;

static void dump_traffic(const FlarmTraffic &t) {
  A(t.location.longitude); A(t.location.latitude);
  D(t.turn_rate); D(t.climb_rate); D(t.climb_rate_avg30s); D(t.relative_north); D(t.relative_east);
  U(t.valid.ToInteger()); U(t.id.value);
  U(raw(t.distance)); U(raw(t.track)); U(raw(t.speed)); U(raw(t.altitude)); U(raw(t.relative_altitude));
  S(t.name); U((uint8_t)t.alarm_level); U((uint8_t)t.type);
  U(t.stealth | t.location_available << 1 | t.track_received << 2 | t.speed_received << 3 | t.altitude_available << 4 |
    t.turn_rate_received << 5 | t.climb_rate_received << 6 | t.climb_rate_avg30s_available << 7);
}
static void dump_list(const TrafficList &l) {
  U(l.list.size());
  for (const auto &t : l.list) dump_traffic(t);
  U(l.modified.ToInteger()); U(l.new_traffic.ToInteger());
}
static void idx(const TrafficList &l, const FlarmTraffic *p) {
  if (p == nullptr) { U(0xffff); return; }
  U(p - l.list.begin());
}
static FlarmTraffic *at(TrafficList &l, const std::string &s) {
  uint64_t i = s == "n" ? 0xffff : hu(s);
  return i < l.list.size() ? &l.list[i] : nullptr;
}
static void names(const FlarmNameDatabase &db) {
  U(std::distance(db.begin(), db.end())); U(db.begin() == db.end());
  for (const auto &r : db) { U(r.id.value); S(r.name); }
}
static void rec(const FlarmNetRecord *r) {
  if (!r) { out += "N "; return; }
  S(r->id); S(r->pilot); S(r->airfield); S(r->plane_type); S(r->registration); S(r->callsign); S(r->frequency);
}
static void ids(const FlarmId *a, unsigned n) { U(n); for (unsigned i = 0; i < n; i++) U(a[i].value); }

static void fresh() {
  std::memset(&cur, 0, sizeof cur); std::memset(&lastd, 0, sizeof lastd);
  std::memset(&basic, 0, sizeof basic); basic.Reset(); basic.clock = TimeStamp{FloatDuration{1.25}};
  dbs = std::make_unique<TrafficDatabases>(); traffic_databases = dbs.get();
  comp = std::make_unique<FlarmComputer>(); calc = std::make_unique<FlarmCalculations>(); pm = std::make_unique<ProfileMap>();
}

static void op(const std::vector<std::string> &a) {
  const std::string &o = a[0];
  auto g = [&](size_t i) -> std::string { return i < a.size() ? a[i] : std::string(); };
  out += o + " ";
  if (o == "pid") {   // FlarmId::Parse(bytes)
    std::string s = unhex(g(1)); char *e; FlarmId id = FlarmId::Parse(s.c_str(), &e); U(id.value); U(e - s.c_str());
  } else if (o == "fmt") { char b[16]; Sv(FlarmId(hu(g(1))).Format(b));
  } else if (o == "tstr") { const char *s = FlarmTraffic::GetTypeString((FlarmTraffic::AircraftType)hu(g(1))); if (s) S(s); else out += "N ";
  } else if (o == "esev") { S(FlarmError::ToString((FlarmError::Severity)hu(g(1))));
  } else if (o == "ecode") { S(FlarmError::ToString((FlarmError::Code)hu(g(1))));
  } else if (o == "tadd" || o == "ladd") {   // tadd:id:rn:re:ra:al:ty:valid:name:flags:track:dist:speed:cr:tr:lon:lat:alt:avg
    TrafficList &l = o == "tadd" ? cur.traffic : lastd.traffic;
    FlarmTraffic *t = l.AllocateTraffic();
    if (!t) { out += "full "; return; }
    t->id = FlarmId(hu(g(1))); t->relative_north = hd(g(2)); t->relative_east = hd(g(3));
    t->relative_altitude = unraw<RoughAltitude>(hu(g(4))); t->alarm_level = (FlarmTraffic::AlarmType)hu(g(5));
    t->type = (FlarmTraffic::AircraftType)hu(g(6));
    { uint32_t v = hu(g(7)); std::memcpy(&t->valid, &v, sizeof v); }
    t->name = unhex(g(8)).c_str(); uint64_t f = hu(g(9));
    t->stealth = f & 1; t->location_available = f >> 1 & 1; t->track_received = f >> 2 & 1; t->speed_received = f >> 3 & 1;
    t->altitude_available = f >> 4 & 1; t->turn_rate_received = f >> 5 & 1; t->climb_rate_received = f >> 6 & 1;
    t->climb_rate_avg30s_available = f >> 7 & 1;
    t->track = unraw<RoughAngle>(hu(g(10))); t->distance = unraw<RoughDistance>(hu(g(11))); t->speed = unraw<RoughSpeed>(hu(g(12)));
    t->climb_rate = hd(g(13)); t->turn_rate = hd(g(14));
    t->location.longitude = Angle::Native(hd(g(15))); t->location.latitude = Angle::Native(hd(g(16)));
    t->altitude = unraw<RoughAltitude>(hu(g(17))); t->climb_rate_avg30s = hd(g(18));
    out += "ok ";
  } else if (o == "tclr") { cur.traffic.Clear();
  } else if (o == "lcopy") { lastd = cur;
  } else if (o == "status") { cur.status.available.Update(TimeStamp{FloatDuration{1.0}}); if (g(1) == "0") cur.status.available.Clear(); U(cur.IsDetected());
  } else if (o == "exp") { cur.Expire(TimeStamp{FloatDuration{hd(g(1))}}); dump_list(cur.traffic);
  } else if (o == "dump") { dump_list(g(1) == "l" ? lastd.traffic : cur.traffic);
  } else if (o == "qcount") { U(cur.traffic.GetActiveTrafficCount());
  } else if (o == "qmax") { idx(cur.traffic, cur.traffic.FindMaximumAlert());
  } else if (o == "qclose") { U(cur.traffic.InCloseRange());
  } else if (o == "qprev") { idx(cur.traffic, cur.traffic.PreviousTraffic(at(cur.traffic, g(1))));
  } else if (o == "qnext") { idx(cur.traffic, cur.traffic.NextTraffic(at(cur.traffic, g(1))));
  } else if (o == "qfirst") { idx(cur.traffic, cur.traffic.FirstTraffic());
  } else if (o == "qlast") { idx(cur.traffic, cur.traffic.LastTraffic());
  } else if (o == "qidx") { FlarmTraffic *t = at(cur.traffic, g(1)); if (t) U(cur.traffic.TrafficIndex(t)); else out += "N ";
  } else if (o == "qid") { idx(cur.traffic, cur.traffic.FindTraffic(FlarmId(hu(g(1)))));
  } else if (o == "qname") { std::string s = unhex(g(1)); idx(cur.traffic, cur.traffic.FindTraffic(s.c_str()));
  } else if (o == "tprop") {   // Eigenschaften eines Ziels
    FlarmTraffic *t = at(cur.traffic, g(1)); if (!t) { out += "N "; return; }
    U(t->HasAlarm()); U(t->HasName()); U(t->IsPowered()); U(t->IsPassive()); A(t->Bearing()); U(t->IsDefined());
  } else if (o == "calc") { D(calc->Average30s(FlarmId(hu(g(1))), TimeStamp{FloatDuration{hd(g(2))}}, hd(g(3))));
    U(calc->averageCalculatorMap.size());
  } else if (o == "clean") { calc->CleanUp(TimeStamp{FloatDuration{hd(g(1))}}); U(calc->averageCalculatorMap.size());
    for (auto &kv : calc->averageCalculatorMap) U(kv.first.value);
  } else if (o == "basic") {   // basic:tav:time:lav:lon:lat:aav:alt
    if (g(1) == "1") basic.time_available.Update(TimeStamp{FloatDuration{1.0}}); else basic.time_available.Clear();
    basic.time = TimeStamp{FloatDuration{hd(g(2))}};
    if (g(3) == "1") basic.location_available.Update(TimeStamp{FloatDuration{1.0}}); else basic.location_available.Clear();
    basic.location.longitude = Angle::Native(hd(g(4))); basic.location.latitude = Angle::Native(hd(g(5)));
    if (g(6) == "1") basic.gps_altitude_available.Update(TimeStamp{FloatDuration{1.0}}); else basic.gps_altitude_available.Clear();
    basic.gps_altitude = hd(g(7));
  } else if (o == "proc") { comp->Process(cur, lastd, basic); dump_list(cur.traffic);
    U(comp->flarm_calculations.averageCalculatorMap.size());
    for (auto &kv : comp->flarm_calculations.averageCalculatorMap) U(kv.first.value);
  } else if (o == "dbon") { traffic_databases = g(1) == "0" ? nullptr : dbs.get();
  } else if (o == "nset") { U(dbs->flarm_names.Set(FlarmId(hu(g(1))), unhex(g(2)).c_str())); names(dbs->flarm_names);
  } else if (o == "nrm") { U(dbs->flarm_names.Remove(FlarmId(hu(g(1))))); names(dbs->flarm_names);
  } else if (o == "nget") { const char *s = dbs->flarm_names.Get(FlarmId(hu(g(1)))); if (s) S(s); else out += "N ";
  } else if (o == "ngetn") { U(dbs->flarm_names.Get(unhex(g(1)).c_str()).value);
  } else if (o == "ngeti") { unsigned m = hu(g(2)); std::vector<FlarmId> b(m + 1); unsigned n = m ? dbs->flarm_names.Get(unhex(g(1)).c_str(), b.data(), m) : 0; ids(b.data(), n);
  } else if (o == "cset") { dbs->flarm_colors.Set(FlarmId(hu(g(1))), (FlarmColor)hu(g(2)));
  } else if (o == "cget") { U((int)dbs->GetColor(FlarmId(hu(g(1)))));
  } else if (o == "team") { dbs->team_flarm_id = FlarmId(hu(g(1)));
  } else if (o == "fget") { U((int)FlarmFriends::GetFriendColor(FlarmId(hu(g(1)))));
  } else if (o == "fset") { if (traffic_databases) FlarmFriends::SetFriendColor(FlarmId(hu(g(1))), (FlarmColor)hu(g(2))); else out += "nodb ";
  } else if (o == "lcall") { const char *s = FlarmDetails::LookupCallsign(FlarmId(hu(g(1)))); if (s) S(s); else out += "N ";
  } else if (o == "lrec") { rec(FlarmDetails::LookupRecord(FlarmId(hu(g(1)))));
  } else if (o == "lid") { U(FlarmDetails::LookupId(unhex(g(1)).c_str()).value);
  } else if (o == "lsec") { U(FlarmDetails::AddSecondaryItem(FlarmId(hu(g(1))), unhex(g(2)).c_str()));
  } else if (o == "lfind") { unsigned m = hu(g(2)); std::vector<FlarmId> b(m + 1); unsigned n = FlarmDetails::FindIdsByCallSign(unhex(g(1)).c_str(), b.data(), m); ids(b.data(), n);
  } else if (o == "tname") { const char *s = dbs->FindNameById(FlarmId(hu(g(1)))); if (s) S(s); else out += "N ";
  } else if (o == "net") {   // FlarmNet-Datei aus Hex laden: ueber temporaere Datei
    std::string data = unhex(g(1)); std::string p = std::string(getenv("TMPDIR") ? getenv("TMPDIR") : "/tmp") + "/k5_flarm_net.tmp";
    { FILE *f = fopen(p.c_str(), "wb"); if (f) { fwrite(data.data(), 1, data.size(), f); fclose(f); } }
    U(FlarmNetReader::LoadFile(Path(p.c_str()), dbs->flarm_net)); remove(p.c_str());
    U(std::distance(dbs->flarm_net.begin(), dbs->flarm_net.end()));
    { unsigned c = 0; for (auto it = dbs->flarm_net.begin(); it != dbs->flarm_net.end(); ++it) ++c; U(c); }
    U(dbs->flarm_net.begin() == dbs->flarm_net.end());
  } else if (o == "netno") { U(FlarmNetReader::LoadFile(Path("/nonexistent_k5/flarmnet.fln"), dbs->flarm_net));
  } else if (o == "nclr") { dbs->flarm_net.Clear(); U(std::distance(dbs->flarm_net.begin(), dbs->flarm_net.end()));
  } else if (o == "lfrec") { unsigned m = hu(g(2)); std::vector<const FlarmNetRecord *> b(m + 1); unsigned n = dbs->flarm_net.FindRecordsByCallSign(unhex(g(1)).c_str(), b.data(), m); U(n); for (unsigned k = 0; k < n; ++k) rec(b[k]);
  } else if (o == "tfind") { U(dbs->FindIdByName(unhex(g(1)).c_str()).value);
  } else if (o == "nfload") {
    std::string data = unhex(g(1));
    MemoryReader mr(std::as_bytes(std::span<const char>(data.data(), data.size()))); BufferedReader br(mr);
    try { LoadFlarmNameFile(br, dbs->flarm_names); out += "ok "; } catch (const std::exception &) { out += "EXC "; }
    names(dbs->flarm_names);
  } else if (o == "nfsave") {
    StringOutputStream sos; BufferedOutputStream bos(sos); SaveFlarmNameFile(bos, dbs->flarm_names); bos.Flush(); Sv(sos.GetValue());
  } else if (o == "pset") { pm->Set(unhex(g(1)), unhex(g(2)).c_str());
  } else if (o == "pload") { Profile::Load(*pm, dbs->flarm_colors);
    U(std::distance(dbs->flarm_colors.begin(), dbs->flarm_colors.end()));
    for (auto &kv : dbs->flarm_colors) { U(kv.first.value); U((int)kv.second); }
  } else if (o == "psave") { Profile::Save(*pm, dbs->flarm_colors);
    for (const char *k : {"FriendsGreen", "FriendsBlue", "FriendsYellow", "FriendsMagenta"}) { const char *v = pm->Get(k); if (v) S(v); else out += "N "; }
  }
}

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    out.clear(); fresh();
    for (auto &t : splitc(line, ' ')) { if (t.empty()) continue; op(splitc(t, ':')); out += "| "; }
    std::cout << out << "\n";
  }
}
