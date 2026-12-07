// Referenz-Treiber k7_glue: Tracking/TrackingGlue.cpp, SkyLines/Glue.cpp und LiveTrack24/Glue.cpp
// (die echten Dateien, direkt eingebunden) gegen verfolgung::glue. Netz, Ereignisschleife und Coroutinen-
// Einspeisung kommen aus ref/k7_stub; die Uhr (PeriodClock) und der Netzzustand sind steuerbar.
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <deque>
#include <iostream>
#include <string>
#include <vector>
#include <sstream>
#include <chrono>
#include <ctime>
#include <map>
#include <mutex>
#include <thread>
#include <condition_variable>
#include <optional>
#include <list>
#include <exception>
#include <coroutine>
#include <forward_list>
#include <memory>
#include <functional>
#include <new>

// PeriodClock mit steuerbarer steady_clock (nur diese Kopfdatei sieht das Makro)
static int64_t k7_now_ns = 0;
namespace std::chrono {
struct k7_steady_clock {
  using rep = int64_t;
  using period = std::nano;
  using duration = std::chrono::nanoseconds;
  using time_point = std::chrono::time_point<k7_steady_clock>;
  static constexpr bool is_steady = true;
  static time_point now() noexcept { return time_point(duration(k7_now_ns)); }
};
}
#define steady_clock k7_steady_clock
#include "time/PeriodClock.hpp"
#undef steady_clock

#include "NMEA/Info.hpp"
#include "NMEA/MoreData.hpp"
#include "NMEA/Derived.hpp"
#include "Geo/GeoPoint.hpp"
#include "Math/Angle.hpp"
#include "time/BrokenDateTime.hpp"
#include "LogFile.hpp"
#include "Tracking/SkyLines/Data.hpp"   // vor Assemble/Protocol: dort gibt es SkyLinesTracking::GeoPoint (Paketstruktur), das Data.hpp sonst verdecken wuerde

static std::deque<int> k7_rand_q;
static int k7_rand() { if (k7_rand_q.empty()) return 0; int v = k7_rand_q.front(); k7_rand_q.pop_front(); return v; }
#define rand k7_rand
#include "Tracking/LiveTrack24/SessionID.cpp"
#undef rand

#include "Tracking/SkyLines/Assemble.cpp"
#include "Tracking/SkyLines/Client.cpp"
#include "Tracking/LiveTrack24/Client.cpp"
#include "io/async/GlobalAsioThread.hpp"

static Cares::Channel k7_channel;
Cares::Channel *global_cares_channel = &k7_channel;
EventLoop &CurlGlobal::GetEventLoop() const noexcept { static EventLoop l; return l; }

static std::vector<std::string> k7_errlog;
static std::string what_of(std::exception_ptr e) {
  try { std::rethrow_exception(e); } catch (const std::exception &x) { return x.what(); } catch (...) { return "?"; }
}
void LogError(std::exception_ptr e, const char *) noexcept { k7_errlog.push_back(what_of(e)); }
void LogError(std::exception_ptr e) noexcept { k7_errlog.push_back(what_of(e)); }

#include "Tracking/SkyLines/Glue.cpp"
#include "Tracking/LiveTrack24/Glue.cpp"
#include "Tracking/TrackingGlue.cpp"

static double hd(const std::string &s) { uint64_t u = std::stoull(s, nullptr, 16); double d; memcpy(&d, &u, 8); return d; }
static std::string dbits(double d) { uint64_t u; memcpy(&u, &d, 8); char b[20]; snprintf(b, sizeof b, "%016llx", (unsigned long long)u); return b; }
static std::string hex(const void *p, size_t n) {
  std::string r; char b[3];
  for (size_t i = 0; i < n; i++) { snprintf(b, sizeof b, "%02x", ((const unsigned char *)p)[i]); r += b; }
  return r.empty() ? "-" : r;
}
static std::string hexs(const std::string &s) { return hex(s.data(), s.size()); }
static std::string unhexs(const std::string &s) {
  std::string v;
  if (s == "-") return v;
  for (size_t i = 0; i + 1 < s.size(); i += 2) v += (char)std::stoul(s.substr(i, 2), nullptr, 16);
  return v;
}
static std::string gpb(const ::GeoPoint &g) { return dbits(g.longitude.Native()) + ":" + dbits(g.latitude.Native()); }
static ::GeoPoint mkgp(double lat_deg, double lon_deg) { return ::GeoPoint(Angle::Degrees(lon_deg), Angle::Degrees(lat_deg)); }
static void setv(Validity &v, bool on) { if (on) v.Update(TimeStamp{FloatDuration{1.0}}); else v.Clear(); }

int main() {
  static CurlGlobal curl;
  static EventLoop loop;
  alignas(TrackingGlue) static unsigned char buf[sizeof(TrackingGlue)];
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream is(line);
    std::vector<std::vector<std::string>> ops(1);
    std::string x;
    while (is >> x) { if (x == ";") ops.emplace_back(); else ops.back().push_back(x); }
    if (ops.size() == 1 && ops[0].empty()) continue;
    // frischer Zustand je Zeile; Speicher vorher auf 0 (das Original laesst LiveTrack24::Glue::state unbelegt)
    memset(buf, 0, sizeof buf);
    k7_next_id = 0; k7_sent.clear(); k7_sent_ids.clear(); k7_urllog.clear(); k7_bodies.clear(); k7_errlog.clear();
    k7_rand_q.clear(); k7_task_busy = false; k7_netstate = NetState::UNKNOWN; k7_now_ns = 0;
    auto *g = new (buf) TrackingGlue(loop, curl);
    std::string out;
    auto add = [&](const std::string &s) { if (!out.empty()) out += "|"; out += s; };
    for (auto &t : ops) {
      if (t.empty()) continue;
      const std::string &op = t[0];
      if (op == "S") {
        TrackingSettings s; s.SetDefaults();
        s.skylines.enabled = t[1] == "1"; s.skylines.roaming = t[2] == "1";
        s.skylines.traffic_enabled = t[3] == "1"; s.skylines.near_traffic_enabled = t[4] == "1";
        s.skylines.interval = (unsigned)std::stoul(t[5]); s.skylines.key = std::stoull(t[6], nullptr, 16);
        s.skylines.cloud.enabled = t[7] == "1" ? TriState::TRUE : t[7] == "0" ? TriState::FALSE : TriState::UNKNOWN;
        s.skylines.cloud.show_thermals = t[8] == "1"; s.skylines.cloud.key = std::stoull(t[9], nullptr, 16);
        s.livetrack24.enabled = t[10] == "1";
        s.livetrack24.server = unhexs(t[11]).c_str(); s.livetrack24.username = unhexs(t[12]).c_str();
        s.livetrack24.password = unhexs(t[13]).c_str();
        s.livetrack24.interval = (unsigned)std::stoul(t[14]);
        s.livetrack24.vehicleType = (LiveTrack24::Settings::VehicleType)std::stoul(t[15]);
        s.livetrack24.vehicle_name = unhexs(t[16]).c_str();
        g->SetSettings(s);
      } else if (op == "R" || op == "Z") {
        auto &c = t[1] == "0" ? g->skylines.client : g->skylines.cloud_client;
        if (c.resolver.has_value()) {
          std::forward_list<AllocatedSocketAddress> l;
          if (op == "R") { l.emplace_front(); }
          c.OnResolverSuccess(std::move(l));
        }
      } else if (op == "P") {
        (t[1] == "0" ? g->skylines.client : g->skylines.cloud_client).SendPing((uint16_t)std::stoul(t[2]));
      } else if (op == "N") {
        k7_netstate = (NetState)std::stoi(t[1]);
      } else if (op == "B") {
        k7_task_busy = t[1] == "1";
      } else if (op == "Q") {
        k7_rand_q.push_back((int)std::stoul(t[1], nullptr, 16));
      } else if (op == "W") {
        k7_bodies.push_back(unhexs(t[1]));
      } else if (op == "E") {
        std::string d = unhexs(t[1]);
        std::vector<unsigned char> v(d.begin(), d.end()); v.resize(v.size() + 8);
        g->skylines.client.OnDatagramReceived(v.data(), d.size());
      } else if (op == "T") {
        k7_now_ns = std::stoll(t[1]);
        MoreData b; b.Reset(); DerivedInfo c; c.Reset();
        unsigned m = (unsigned)std::stoul(t[13], nullptr, 16);
        b.clock = TimeStamp{FloatDuration{hd(t[5])}};
        b.time = TimeStamp{FloatDuration{hd(t[6])}};
        b.date_time_utc.year = (unsigned)std::stoul(t[7]); b.date_time_utc.month = (unsigned)std::stoul(t[8]);
        b.date_time_utc.day = (unsigned)std::stoul(t[9]); b.date_time_utc.hour = (unsigned)std::stoul(t[10]);
        b.date_time_utc.minute = (unsigned)std::stoul(t[11]); b.date_time_utc.second = (unsigned)std::stoul(t[12]);
        setv(b.time_available, m & 1); b.gps.real = m & 2;
        setv(b.location_available, m & 4); b.location = mkgp(hd(t[14]), hd(t[15]));
        b.track = Angle::Degrees(hd(t[16])); setv(b.track_available, m & 16);
        b.ground_speed = hd(t[17]); setv(b.ground_speed_available, m & 8);
        b.baro_altitude = hd(t[18]); setv(b.baro_altitude_available, m & 32);
        b.gps_altitude = hd(t[19]); setv(b.gps_altitude_available, m & 64);
        b.nav_altitude = hd(t[20]);
        c.flight.flying = m & 128; c.circling = m & 256;
        c.climb_start_time = TimeStamp{FloatDuration{hd(t[21])}}; c.climb_start_altitude = hd(t[22]);
        c.climb_start_altitude_te = hd(t[23]);
        c.cruise_start_time = TimeStamp{FloatDuration{hd(t[24])}}; c.cruise_start_altitude = hd(t[25]);
        c.cruise_start_altitude_te = hd(t[26]);
        c.climb_start_location = mkgp(hd(t[27]), hd(t[28])); c.cruise_start_location = mkgp(hd(t[29]), hd(t[30]));
        g->OnTimer(b, c);
      } else if (op == "D") {
        std::string r;
        for (auto &[id, tr] : g->skylines_data.traffic)
          r += "t" + std::to_string(id) + "," + std::to_string(tr.time_of_day.count()) + "," + gpb(tr.location) + "," +
               std::to_string(tr.altitude) + "," + dbits(tr.bearing.Native()) + "," + dbits(tr.vario) + "," +
               (tr.netto ? dbits(*tr.netto) : "-") + "," + dbits(tr.turn) + "," + std::to_string((long long)tr.ts) + ";";
        for (auto &[id, n] : g->skylines_data.user_names) r += "n" + std::to_string(id) + "," + hexs(n) + ";";
        for (auto &w : g->skylines_data.waves)
          r += "w" + std::to_string(w.time_of_day.count()) + "," + gpb(w.a) + "," + gpb(w.b) + ";";
        for (auto &h : g->skylines_data.thermals)
          r += "h" + gpb(h.bottom_location) + "," + dbits(h.bottom_location.altitude) + "," + gpb(h.top_location) + "," +
               dbits(h.top_location.altitude) + "," + dbits(h.lift) + ";";
        add("D:" + (r.empty() ? std::string("-") : r));
      }
      for (size_t i = 0; i < k7_sent.size(); i++) add("p" + std::to_string(k7_sent_ids[i]) + ":" + hex(k7_sent[i].data(), k7_sent[i].size()));
      k7_sent.clear(); k7_sent_ids.clear();
      for (auto &u : k7_urllog) add("u:" + hexs(u));
      k7_urllog.clear();
      for (auto &e : k7_errlog) add("e:" + hexs(e));
      k7_errlog.clear();
      char sb[40];
      snprintf(sb, sizeof sb, "s:%d%d%d%d%d", (int)g->skylines.client.IsDefined(), (int)g->skylines.client.IsConnected(),
               (int)g->skylines.cloud_client.IsDefined(), (int)g->skylines.cloud_client.IsConnected(),
               (int)(g->skylines.queue != nullptr));
      add(sb);
    }
    std::cout << (out.empty() ? "-" : out) << "\n";
    g->~TrackingGlue();
  }
  return 0;
}
