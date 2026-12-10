// Differenztest k7_lt24: Tracking/LiveTrack24 (SessionID.cpp, Client.cpp) gegen verfolgung::livetrack24.
// Netz (curl/Coroutine-Anfrage) wird durch ref/k7_stub ersetzt: URL wird erfasst, Antwort kommt aus k7_body.
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <iostream>
#include <string>
#include <vector>
#include <sstream>
#include <chrono>

#include "Geo/GeoPoint.hpp"
#include "Math/Angle.hpp"

static int k7_rand_val = 0;
static int k7_rand() { return k7_rand_val; }
#define rand k7_rand
#include "Tracking/LiveTrack24/SessionID.cpp"
#undef rand
#include "Tracking/LiveTrack24/Client.cpp"
#include "co/Task.hxx"

static std::string hexs(const std::string &b) {
  if (b.empty()) return "-";
  std::string r; char t[3];
  for (unsigned char c : b) { snprintf(t, 3, "%02x", c); r += t; }
  return r;
}
static std::string unhex(const std::string &s) {
  std::string r;
  if (s == "-") return r;
  for (size_t i = 0; i + 1 < s.size(); i += 2) r += (char)strtoul(s.substr(i, 2).c_str(), nullptr, 16);
  return r;
}
static double hd(const std::string &s) { uint64_t u = strtoull(s.c_str(), nullptr, 16); double d; memcpy(&d, &u, 8); return d; }

struct Res { bool err = false; std::string what; bool has_val = false; unsigned val = 0; };

template<typename T>
static Co::EagerTask<void> go(Co::Task<T> t, Res &r) {
  try {
    if constexpr (std::is_void_v<T>) co_await std::move(t);
    else { r.val = co_await std::move(t); r.has_val = true; }
  } catch (const std::exception &e) { r.err = true; r.what = e.what(); }
}

int main() {
  static CurlGlobal g;
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream is(line);
    std::vector<std::string> t; std::string x;
    while (is >> x) t.push_back(x);
    if (t.empty()) continue;
    std::string out;
    if (t[0] == "sid") {
      k7_rand_val = (int)strtoul(t[1].c_str(), nullptr, 16);
      char b[32]; snprintf(b, 32, "%08x", LiveTrack24::GenerateSessionID()); out = b;
    } else if (t[0] == "sidu") {
      k7_rand_val = (int)strtoul(t[1].c_str(), nullptr, 16);
      char b[32]; snprintf(b, 32, "%08x", LiveTrack24::GenerateSessionID((uint32_t)strtoul(t[2].c_str(), nullptr, 16))); out = b;
    } else {
      LiveTrack24::Client c(g);
      k7_url.clear();
      std::string srv = unhex(t[1]);
      c.SetServer(srv.c_str());
      Res r;
      auto sid = [&](int i) { return (uint32_t)strtoul(t[i].c_str(), nullptr, 16); };
      if (t[0] == "login") {
        std::string u = unhex(t[2]), p = unhex(t[3]); k7_body = unhex(t[4]);
        go(c.GetUserID(u.c_str(), p.c_str()), r);
      } else if (t[0] == "start") {
        std::string u = unhex(t[3]), p = unhex(t[4]), vn = unhex(t[6]); k7_body = unhex(t[7]);
        go(c.StartTracking(sid(2), u.c_str(), p.c_str(), 60, (LiveTrack24::VehicleType)atoi(t[5].c_str()), vn.c_str()), r);
      } else if (t[0] == "pos") {
        k7_body = unhex(t[10]);
        GeoPoint gp(Angle::Degrees(hd(t[5])), Angle::Degrees(hd(t[4])));
        auto tp = std::chrono::system_clock::time_point(std::chrono::duration_cast<std::chrono::system_clock::duration>(std::chrono::microseconds(strtoll(t[9].c_str(), nullptr, 10))));
        go(c.SendPosition(sid(2), (unsigned)strtoul(t[3].c_str(), nullptr, 10), gp, (unsigned)strtoul(t[6].c_str(), nullptr, 10), (unsigned)strtoul(t[7].c_str(), nullptr, 10), Angle::Degrees(hd(t[8])), tp), r);
      } else if (t[0] == "end") {
        k7_body = unhex(t[4]);
        go(c.EndTracking(sid(2), (unsigned)strtoul(t[3].c_str(), nullptr, 10)), r);
      }
      out = hexs(k7_url) + "|";
      if (r.err) out += "err:" + hexs(r.what);
      else if (r.has_val) out += "ok:" + std::to_string(r.val);
      else out += "ok";
    }
    std::cout << out << "\n";
  }
}
