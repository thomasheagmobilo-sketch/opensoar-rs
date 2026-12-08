// Referenz-Treiber k18_cloud: Cloud/Serialiser, Client, Thermal, Data und ToKML (ohne Netzwerk, Sender, R*-Abfrage).
// Die Original-.cpp-Dateien sind direkt eingebunden. Die Uhren (steady_clock/system_clock) sind Attrappen:
// now() ist hier ueberschrieben und liefert die per "clk:<steady_ns>:<system_us>" gesetzten Werte.
// Eine Zeile = ein Szenario; Operationen durch Leerzeichen getrennt, Argumente durch ':'.
// Doubles als 16-stelliges Hex ihrer Bits, Strome als Hex ("-" = leer). Adresse: a4-<8 Hex>-<Port>, a6-<32 Hex>-<Port>, a0 (AF_UNSPEC).
#include <chrono>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <iostream>
#include <memory>
#include <sstream>
#include <string>
#include <vector>

static int64_t k18_steady_ns = 0;
static int64_t k18_system_us = 0;
#include <thread>
#include <mutex>
#include <condition_variable>
// 08.12.: Keine Neudefinition von std::chrono::*::now() mehr (Android, statische libc++: doppeltes Symbol).
// Stattdessen abgeleitete Uhren mit eigenem now(); per Makro nur in den unten eingebundenen Originalquellen aktiv.
namespace std { namespace chrono {
struct k18_steady_clock : steady_clock { static time_point now() noexcept { return time_point(duration(k18_steady_ns)); } };
struct k18_system_clock : system_clock { static time_point now() noexcept { return time_point(duration(k18_system_us)); } };
}}
static_assert(std::is_same_v<std::chrono::steady_clock::duration, std::chrono::nanoseconds>);
static_assert(std::is_same_v<std::chrono::system_clock::duration, std::chrono::microseconds>);

#define steady_clock k18_steady_clock
#define system_clock k18_system_clock
#include "Geo/GeoPoint.hpp"
#include "Math/Angle.hpp"

#include "net/AddressInfo.cxx"
#include "net/Resolver.cxx"
#include "net/SocketAddress.cxx"
#include "net/AllocatedSocketAddress.cxx"
#include "net/SocketError.cxx"
#include "net/IPv4Address.cxx"
#include "net/IPv6Address.cxx"
#include "net/HostParser.cxx"
#include "net/ToString.cxx"

#include "Tracking/SkyLines/Assemble.cpp"
#include "Cloud/Serialiser.cpp"
#include "Cloud/Client.cpp"
#include "Cloud/Thermal.cpp"
#include "Cloud/Data.cpp"
#define main k18_kml_main
#include "Cloud/ToKML.cpp"
#undef main

#undef steady_clock
#undef system_clock
#include "io/MemoryReader.hxx"

namespace {

std::string hex(const std::string &b) {
  if (b.empty()) return "-";
  std::string o;
  char t[3];
  for (unsigned char c : b) { snprintf(t, sizeof t, "%02x", c); o += t; }
  return o;
}
std::string unhex(const std::string &s) {
  std::string o;
  if (s == "-") return o;
  for (size_t i = 0; i + 1 < s.size(); i += 2) o.push_back((char)strtoul(s.substr(i, 2).c_str(), nullptr, 16));
  return o;
}
double hd(const std::string &s) { uint64_t u = strtoull(s.c_str(), nullptr, 16); double d; memcpy(&d, &u, 8); return d; }
std::string dbits(double d) { uint64_t u; memcpy(&u, &d, 8); char t[20]; snprintf(t, sizeof t, "%016llx", (unsigned long long)u); return t; }
std::vector<std::string> split(const std::string &s, char c) {
  std::vector<std::string> v; std::string cur; std::istringstream is(s);
  while (std::getline(is, cur, c)) v.push_back(cur);
  if (!s.empty() && s.back() == c) v.push_back("");
  return v;
}

struct MemOut : OutputStream {
  std::string s;
  void Write(std::span<const std::byte> src) override { s.append((const char *)src.data(), src.size()); }
};

AllocatedSocketAddress mkaddr(const std::string &t) {
  AllocatedSocketAddress a;
  auto p = split(t, '-');
  if (p[0] == "a4") {
    sockaddr_in sin; memset(&sin, 0, sizeof sin);
#ifdef __APPLE__
    sin.sin_len = sizeof sin;
#endif
    sin.sin_family = AF_INET;
    std::string b = unhex(p[1]); memcpy(&sin.sin_addr, b.data(), 4);
    sin.sin_port = htons((uint16_t)atoi(p[2].c_str()));
    a = SocketAddress((const sockaddr *)&sin, sizeof sin);
  } else if (p[0] == "a6") {
    sockaddr_in6 sin; memset(&sin, 0, sizeof sin);
#ifdef __APPLE__
    sin.sin6_len = sizeof sin;
#endif
    sin.sin6_family = AF_INET6;
    std::string b = unhex(p[1]); memcpy(&sin.sin6_addr, b.data(), 16);
    sin.sin6_port = htons((uint16_t)atoi(p[2].c_str()));
    a = SocketAddress((const sockaddr *)&sin, sizeof sin);
  } else {
    sockaddr_in sin; memset(&sin, 0, sizeof sin);
#ifdef __APPLE__
    sin.sin_len = sizeof sin;
#endif
    sin.sin_family = AF_UNSPEC;
    a = SocketAddress((const sockaddr *)&sin, sizeof sin);
  }
  return a;
}

std::string addr_str(SocketAddress address) {
  char host[NI_MAXHOST], serv[NI_MAXSERV];
  int ret = getnameinfo(address.GetAddress(), address.GetSize(), host, sizeof(host), serv, sizeof(serv),
                        NI_NUMERICHOST | NI_NUMERICSERV);
  std::string s = ret == 0 ? host : "unkown";
  return hex(s) + "/" + std::to_string(address.GetPort());
}

std::string ex_text(const std::exception &e) {
  std::string w = e.what();
  if (w.rfind("Failed to resolve", 0) == 0) return "Ex:" + w.substr(0, w.rfind(": "));   /* gai_strerror-Text ist plattformabhaengig */
  return "Ex:" + w;
}

std::string dump(const CloudData &d) {
  std::string o = "N" + std::to_string(d.clients.next_id);
  for (const auto &c : d.clients)
    o += " C:" + std::to_string(c.id) + "," + [&] { char t[20]; snprintf(t, sizeof t, "%llx", (unsigned long long)c.key); return std::string(t); }() +
         "," + std::to_string(c.stamp.time_since_epoch().count()) + "," + std::to_string(c.wants_traffic.time_since_epoch().count()) +
         "," + std::to_string(c.wants_thermals.time_since_epoch().count()) + "," + dbits(c.location.longitude.Native()) +
         "," + dbits(c.location.latitude.Native()) + "," + std::to_string(c.altitude) + "," + addr_str(c.address);
  for (const auto &t : d.thermals) {
    char t1[20]; snprintf(t1, sizeof t1, "%llx", (unsigned long long)t.client_key);
    o += std::string(" T:") + t1 + "," + std::to_string(t.time.time_since_epoch().count()) + "," +
         dbits(t.bottom_location.longitude.Native()) + "," + dbits(t.bottom_location.latitude.Native()) + "," + dbits(t.bottom_location.altitude) +
         "," + dbits(t.top_location.longitude.Native()) + "," + dbits(t.top_location.latitude.Native()) + "," + dbits(t.top_location.altitude) +
         "," + dbits(t.lift);
  }
  return o;
}


}  // namespace

static std::unique_ptr<CloudData> cur;

static void (*volatile k18_kml_clients)(BufferedOutputStream &, const CloudClientContainer &) = ToKML;
static void (*volatile k18_kml_thermals)(BufferedOutputStream &, const CloudThermalContainer &) = ToKML;
static void (*volatile k18_kml_data)(BufferedOutputStream &, const CloudData &) = ToKML;

static std::string run(const std::string &line) {
  cur.reset(new CloudData());
  std::string ser_buf;  // Serialiser-Ausgabe
  std::vector<std::string> out;
  std::istringstream ls(line);
  std::string op;
  while (ls >> op) {
    auto a = split(op, ':');
    const std::string &k = a[0];
    try {
      if (k == "clk") { k18_steady_ns = atoll(a[1].c_str()); k18_system_us = atoll(a[2].c_str()); }
      else if (k == "cl") {
        GeoPoint g(Angle::Degrees(hd(a[3])), Angle::Degrees(hd(a[4])));
        auto ad = mkaddr(a[1]);
        auto &c = cur->clients.Make(ad, strtoull(a[2].c_str(), nullptr, 16), g, atoi(a[5].c_str()));
        out.push_back("id" + std::to_string(c.id));
      } else if (k == "th") {
        AGeoPoint b(GeoPoint(Angle::Degrees(hd(a[2])), Angle::Degrees(hd(a[3]))), hd(a[4]));
        AGeoPoint t(GeoPoint(Angle::Degrees(hd(a[5])), Angle::Degrees(hd(a[6]))), hd(a[7]));
        cur->thermals.Make(strtoull(a[1].c_str(), nullptr, 16), b, t, hd(a[8]));
      } else if (k == "fnd") {
        auto *c = cur->clients.Find(strtoull(a[1].c_str(), nullptr, 16));
        out.push_back(c ? "f" + std::to_string(c->id) : "f-");
      } else if (k == "exc") cur->clients.Expire(std::chrono::steady_clock::time_point(std::chrono::nanoseconds(atoll(a[1].c_str()))));
      else if (k == "ext") cur->thermals.Expire(std::chrono::steady_clock::time_point(std::chrono::nanoseconds(atoll(a[1].c_str()))));
      else if (k == "clr") { cur->clients.clear(); cur->thermals.clear(); }
      else if (k == "sav" || k == "savc" || k == "savt") {
        MemOut m;
        { Serialiser s(m);
          if (k == "sav") cur->Save(s); else if (k == "savc") cur->clients.Save(s); else cur->thermals.Save(s);
          s.Flush(); }
        out.push_back(hex(m.s));
      } else if (k == "ld") {
        std::string b = unhex(a[1]);
        cur.reset(new CloudData());
        MemoryReader mr(std::span<const std::byte>((const std::byte *)b.data(), b.size()));
        Deserialiser d(mr);
        try { cur->Load(d); out.push_back("ok"); } catch (const std::exception &e) { out.push_back(ex_text(e)); }
      } else if (k == "rt") {  // Server-Neustart: speichern, Uhren setzen, in leere Daten laden
        MemOut m;
        { Serialiser s(m); cur->Save(s); s.Flush(); }
        k18_steady_ns = atoll(a[1].c_str()); k18_system_us = atoll(a[2].c_str());
        cur.reset(new CloudData());
        MemoryReader mr(std::span<const std::byte>((const std::byte *)m.s.data(), m.s.size()));
        Deserialiser d(mr);
        try { cur->Load(d); out.push_back("ok"); } catch (const std::exception &e) { out.push_back(ex_text(e)); }
      } else if (k == "dmp") out.push_back(dump(*cur));
      else if (k == "kml") {
        MemOut m1, m2, m3;
        { BufferedOutputStream b(m1); k18_kml_clients(b, cur->clients); b.Flush(); }
        { BufferedOutputStream b(m2); k18_kml_thermals(b, cur->thermals); b.Flush(); }
        { BufferedOutputStream b(m3); k18_kml_data(b, *cur); b.Flush(); }
        out.push_back(hex(m1.s) + "," + hex(m2.s) + "," + hex(m3.s));
      } else if (k == "fmtf") {
        out.push_back(hex(fmt::format("{:f}", hd(a[1]))));
      } else if (k == "res") {
        static constexpr auto hints = MakeAddrInfo(AI_NUMERICHOST, AF_UNSPEC, SOCK_DGRAM);
        std::string node = unhex(a[1]);
        try {
          const auto ai = Resolve(node.c_str(), a[2].c_str(), &hints);
          AllocatedSocketAddress ad; ad = ai.front();
          out.push_back(addr_str(ad));
        } catch (const std::exception &e) { out.push_back(ex_text(e)); }
      } else if (k == "w") {  // Serialiser-Schreiboperationen: w:<kind>:<arg>
        MemOut m;
        { Serialiser s(m);
          const std::string &w = a[1];
          if (w == "8") s.Write8(strtoul(a[2].c_str(), nullptr, 16));
          else if (w == "16") s.Write16(strtoul(a[2].c_str(), nullptr, 16));
          else if (w == "32") s.Write32(strtoul(a[2].c_str(), nullptr, 16));
          else if (w == "64") s.Write64(strtoull(a[2].c_str(), nullptr, 16));
          else if (w == "f") { uint32_t u = strtoul(a[2].c_str(), nullptr, 16); float f; memcpy(&f, &u, 4); s.WriteFloat(f); }
          else if (w == "d") s.WriteDouble(hd(a[2]));
          else if (w == "s") { std::string b = unhex(a[2]); s.WriteString(b); }
          else if (w == "sn") { std::string b(strtoul(a[2].c_str(), nullptr, 10), (char)strtoul(a[3].c_str(), nullptr, 16)); s.WriteString(b); }
          else if (w == "sys") s << std::chrono::system_clock::time_point(std::chrono::microseconds(atoll(a[2].c_str())));
          else if (w == "ste") s << std::chrono::steady_clock::time_point(std::chrono::nanoseconds(atoll(a[2].c_str())));
          s.Flush(); }
        std::string h = hex(m.s);
        out.push_back(h.size() > 400 ? "len" + std::to_string(m.s.size()) + "," + hex(m.s.substr(0, 4)) + "," + hex(m.s.substr(m.s.size() - 4)) : h);
      } else if (k == "r") {  // Deserialiser: r:<stream>:<kind>
        std::string b = unhex(a[1]);
        MemoryReader mr(std::span<const std::byte>((const std::byte *)b.data(), b.size()));
        Deserialiser d(mr);
        try {
          const std::string &w = a[2];
          char t[40];
          if (w == "8") out.push_back(std::to_string(d.Read8()));
          else if (w == "16") out.push_back(std::to_string(d.Read16()));
          else if (w == "32") out.push_back(std::to_string(d.Read32()));
          else if (w == "64") out.push_back(std::to_string(d.Read64()));
          else if (w == "f") { float f = d.ReadFloat(); uint32_t u; memcpy(&u, &f, 4); snprintf(t, sizeof t, "%08x", u); out.push_back(t); }
          else if (w == "d") out.push_back(dbits(d.ReadDouble()));
          else if (w == "s") { std::string s = d.ReadString(); out.push_back(s.size() > 100 ? "len" + std::to_string(s.size()) : hex(s)); }
          else if (w == "sys") { std::chrono::system_clock::time_point tp; d >> tp; out.push_back(std::to_string(tp.time_since_epoch().count())); }
          else if (w == "ste") { std::chrono::steady_clock::time_point tp; d >> tp; out.push_back(std::to_string(tp.time_since_epoch().count())); }
        } catch (const std::exception &e) { out.push_back(ex_text(e)); }
      }
    } catch (const std::exception &e) { out.push_back(ex_text(e)); }
  }
  std::string r;
  for (auto &s : out) { if (!r.empty()) r += " "; r += s; }
  return r.empty() ? "-" : r;
}

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    k18_steady_ns = 0; k18_system_us = 0;
    std::cout << run(line) << "\n";
  }
  return 0;
}
