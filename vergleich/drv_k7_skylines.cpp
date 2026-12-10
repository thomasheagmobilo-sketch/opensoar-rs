// Referenz-Treiber k7_skylines: SkyLines-Paketbau (Assemble), Export/Import, Key, Queue, Client-/Server-Empfang.
// Die Original-.cpp-Dateien sind direkt eingebunden; Netz/Ereignisse kommen aus ref/k7_stub.
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <deque>
#include <iostream>
#include <string>
#include <vector>
#include <sstream>

#include "NMEA/Info.hpp"
#include "Geo/GeoPoint.hpp"
#include "Math/Angle.hpp"

// rand() fuer Key.cpp: vorgegebene Werte (die Rust-Fassung bekommt dieselben als Parameter)
static std::deque<int> k7_rand_q;
static int k7_rand() { int v = k7_rand_q.front(); k7_rand_q.pop_front(); return v; }
#define rand k7_rand
#define PN_LINUX_AUS
#include "plattform_nachstellen.h"
#include "Tracking/SkyLines/Key.cpp"
#define PN_LINUX_ZURUECK
#include "plattform_nachstellen.h"
#undef rand

#include "Tracking/SkyLines/Assemble.cpp"
#include "Tracking/SkyLines/Client.cpp"
#include "Tracking/SkyLines/Server.cpp"
#include "Tracking/SkyLines/Queue.hpp"
#include "Tracking/SkyLines/Handler.hpp"
#include "Tracking/SkyLines/Import.hpp"

using namespace SkyLinesTracking;

static double hd(const std::string &s) {
  uint64_t u = std::stoull(s, nullptr, 16); double d; memcpy(&d, &u, 8); return d;
}
static std::string dbits(double d) {
  uint64_t u; memcpy(&u, &d, 8); char b[20]; snprintf(b, sizeof b, "%016llx", (unsigned long long)u); return b;
}
static std::string hex(const void *p, size_t n) {
  std::string r; char b[3];
  for (size_t i = 0; i < n; i++) { snprintf(b, sizeof b, "%02x", ((const unsigned char *)p)[i]); r += b; }
  return r.empty() ? "-" : r;
}
static std::vector<unsigned char> unhex(const std::string &s) {
  std::vector<unsigned char> v;
  if (s == "-") return v;
  for (size_t i = 0; i + 1 < s.size(); i += 2) v.push_back((unsigned char)std::stoul(s.substr(i, 2), nullptr, 16));
  return v;
}
static uint64_t h64(const std::string &s) { return std::stoull(s, nullptr, 16); }
static std::string gp(const ::GeoPoint &g) { return dbits(g.longitude.Native()) + ":" + dbits(g.latitude.Native()); }
static ::GeoPoint mkgp(double lat_deg, double lon_deg) {
  return ::GeoPoint(Angle::Degrees(lon_deg), Angle::Degrees(lat_deg));
}

struct H final : Handler {
  std::string out;
  void add(const std::string &s) { if (!out.empty()) out += "|"; out += s; }
  void OnAck(unsigned id) override { add("ack:" + std::to_string(id)); }
  void OnTraffic(uint32_t pid, unsigned t, const ::GeoPoint &l, int alt) override {
    add("traffic:" + std::to_string(pid) + "," + std::to_string(t) + "," + gp(l) + "," + std::to_string(alt));
  }
  void OnUserName(uint32_t id, const char *name) override {
    add("name:" + std::to_string(id) + "," + hex(name, strlen(name)));
  }
  void OnWave(unsigned t, const ::GeoPoint &a, const ::GeoPoint &b) override {
    add("wave:" + std::to_string(t) + "," + gp(a) + "," + gp(b));
  }
  void OnThermal(unsigned t, const AGeoPoint &bo, const AGeoPoint &to, double lift) override {
    add("thermal:" + std::to_string(t) + "," + gp(bo) + "," + dbits(bo.altitude) + "," +
        gp(to) + "," + dbits(to.altitude) + "," + dbits(lift));
  }
  void OnSkyLinesError(std::exception_ptr) override {}
};

struct S final : Server {
  std::string out;
  uint32_t last_ack_n = 0;
  S(EventLoop &l) : Server(l, SocketAddress()) {}
  void OnPing(const Client &c, unsigned id) override {
    size_t n = k7_sent.size();
    Server::OnPing(c, id);
    out = "ping:" + std::to_string(c.key) + "," + std::to_string(id) + "," +
          (k7_sent.size() > n ? hex(k7_sent.back().data(), k7_sent.back().size()) : "-");
  }
  void OnFix(const Client &c, std::chrono::milliseconds t, const ::GeoPoint &l, int alt) override {
    out = "fix:" + std::to_string(c.key) + "," + std::to_string(t.count()) + "," + gp(l) + "," + std::to_string(alt);
  }
  void OnTrafficRequest(const Client &c, bool n) override {
    out = "trafficreq:" + std::to_string(c.key) + "," + std::to_string(n);
  }
  void OnUserNameRequest(const Client &c, uint32_t id) override {
    out = "namereq:" + std::to_string(c.key) + "," + std::to_string(id);
  }
  void OnWaveSubmit(const Client &c, std::chrono::milliseconds t, const ::GeoPoint &a, const ::GeoPoint &b,
                    int bo, int to, double lift) override {
    out = "wavesub:" + std::to_string(c.key) + "," + std::to_string(t.count()) + "," + gp(a) + "," + gp(b) + "," +
          std::to_string(bo) + "," + std::to_string(to) + "," + dbits(lift);
  }
  void OnWaveRequest(const Client &c) override { out = "wavereq:" + std::to_string(c.key); }
  void OnThermalSubmit(const Client &c, std::chrono::milliseconds t, const ::GeoPoint &bl, int ba,
                       const ::GeoPoint &tl, int ta, double lift) override {
    out = "thermalsub:" + std::to_string(c.key) + "," + std::to_string(t.count()) + "," + gp(bl) + "," +
          std::to_string(ba) + "," + gp(tl) + "," + std::to_string(ta) + "," + dbits(lift);
  }
  void OnThermalRequest(const Client &c) override { out = "thermalreq:" + std::to_string(c.key); }
  void OnError(std::exception_ptr) override {}
};

static void setv(Validity &v, bool on) { if (on) v.Update(TimeStamp{FloatDuration{1.0}}); else v.Clear(); }

int main() {
  EventLoop loop;
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream is(line);
    std::vector<std::string> t; std::string w;
    while (is >> w) t.push_back(w);
    std::string o;
    const std::string &op = t[0];
    if (op == "ping") { auto p = MakePing(h64(t[1]), atoi(t[2].c_str())); o = hex(&p, sizeof p); }
    else if (op == "ack") { auto p = MakeAck(h64(t[1]), atoi(t[2].c_str()), (uint32_t)h64(t[3])); o = hex(&p, sizeof p); }
    else if (op == "fix") {
      auto p = MakeFix(h64(t[1]), (uint32_t)h64(t[2]), (uint32_t)h64(t[3]), mkgp(hd(t[4]), hd(t[5])),
                       Angle::Degrees(hd(t[6])), hd(t[7]), hd(t[8]), atoi(t[9].c_str()), hd(t[10]),
                       (unsigned)h64(t[11]));
      o = hex(&p, sizeof p);
    } else if (op == "tofix") {
      NMEAInfo b; b.Reset();
      unsigned m = (unsigned)h64(t[2]);
      b.time = TimeStamp{FloatDuration{hd(t[3])}}; b.time_available.Update(TimeStamp{FloatDuration{1.0}});
      b.location = mkgp(hd(t[4]), hd(t[5])); setv(b.location_available, m & 1);
      b.track = Angle::Degrees(hd(t[6])); setv(b.track_available, m & 2);
      b.ground_speed = hd(t[7]); setv(b.ground_speed_available, m & 4);
      b.indicated_airspeed = hd(t[8]); setv(b.airspeed_available, m & 8);
      b.baro_altitude = hd(t[9]); setv(b.baro_altitude_available, m & 16);
      b.gps_altitude = hd(t[10]); setv(b.gps_altitude_available, m & 32);
      b.total_energy_vario = hd(t[11]); setv(b.total_energy_vario_available, m & 64);
      b.netto_vario = hd(t[12]); setv(b.netto_vario_available, m & 128);
      b.noncomp_vario = hd(t[13]); setv(b.noncomp_vario_available, m & 256);
      b.engine_noise_level = (unsigned)h64(t[14]); setv(b.engine_noise_level_available, m & 512);
      auto p = ToFix(h64(t[1]), b); o = hex(&p, sizeof p);
    } else if (op == "thermalsub") {
      auto p = MakeThermalSubmit(h64(t[1]), (uint32_t)h64(t[2]), mkgp(hd(t[3]), hd(t[4])), atoi(t[5].c_str()),
                                 mkgp(hd(t[6]), hd(t[7])), atoi(t[8].c_str()), hd(t[9]));
      o = hex(&p, sizeof p);
    } else if (op == "thermalreq") { auto p = MakeThermalRequest(h64(t[1])); o = hex(&p, sizeof p); }
    else if (op == "trafficreq") {
      auto p = MakeTrafficRequest(h64(t[1]), t[2] == "1", t[3] == "1", t[4] == "1"); o = hex(&p, sizeof p);
    } else if (op == "namereq") { auto p = MakeUserNameRequest(h64(t[1]), (uint32_t)h64(t[2])); o = hex(&p, sizeof p); }
    else if (op == "export") { auto p = ExportGeoPoint(mkgp(hd(t[1]), hd(t[2]))); o = hex(&p, sizeof p); }
    else if (op == "import") {
      auto v = unhex(t[1]); SkyLinesTracking::GeoPoint g; memcpy(&g, v.data(), 8);
      o = gp(ImportGeoPoint(g)) + "," + std::to_string(ImportTimeMs(g.latitude).count());
    } else if (op == "key") {
      k7_rand_q.clear(); k7_rand_q.push_back((int)h64(t[1])); k7_rand_q.push_back((int)h64(t[2]));
      char b[20]; snprintf(b, sizeof b, "%016llx", (unsigned long long)GenerateKey()); o = b;
    } else if (op == "queue") {
      Queue q; std::string r;
      for (size_t i = 1; i < t.size(); i++) {
        if (t[i][0] == 'P') {
          auto p = MakeFix(1, 1, (uint32_t)h64(t[i].substr(1)), ::GeoPoint::Invalid(), Angle::Zero(), 0, 0, 0, 0, 0);
          q.Push(p);
        } else if (t[i] == "E") r += q.IsEmpty() ? "1," : "0,";
        else if (!q.IsEmpty()) {
          uint32_t a = FromBE32(q.Peek().time); uint32_t b = FromBE32(q.Pop().time);
          r += std::to_string(a) + "/" + std::to_string(b) + ",";
        } else r += "-,";
      }
      o = r.empty() ? "-" : r;
    } else if (op == "client") {
      H h; Client c(loop, &h); auto v = unhex(t[1]);
      v.resize(v.size() + 1); v.pop_back();
      c.OnDatagramReceived(v.data(), v.size());
      o = h.out.empty() ? "-" : h.out;
    } else if (op == "server") {
      S s(loop); auto v = unhex(t[2]); size_t len = std::stoul(t[1]);
      std::vector<unsigned char> buf(4096, 0); memcpy(buf.data(), v.data(), v.size());
      Server::Client c; c.key = 0;
      s.OnDatagramReceived(std::move(c), buf.data(), len);
      o = s.out.empty() ? "-" : s.out;
    } else o = "?";
    printf("%s\n", o.c_str());
  }
  return 0;
}
