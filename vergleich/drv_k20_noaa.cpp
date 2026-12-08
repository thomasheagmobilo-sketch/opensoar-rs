// Referenz-Treiber (Welle k20, Modul k20_noaa): ORIGINAL NOAADownloader.cpp, NOAAUpdater.cpp und NOAAGlue.cpp,
// eingebunden mit Stubs (ref/k20_stub): Co::Task ohne Coroutinen, Antworten statt curl, Profil als Tabelle, NowUTC() = vorgegebene Zeit.
// Zeile: noaa <jetzt> <profil|N> <anzahl_ops> {op ...}   Texte = Hex der Bytes ("-" = leer, "N" = fehlt)
//  loads <hex> | load | save | add <code> | net <m|t> <code> <ok|fail> <hex> | upd <index> | updall
#include <list>
#include <string>
#include <string_view>
#include <memory>
#include <functional>
#include <chrono>
#include <vector>
#include <map>
#include <exception>
#include <stdexcept>
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <cstdlib>
#include <iostream>
#include <sstream>
#include <cassert>
#include "Weather/METAR.hpp"
#include "Weather/ParsedMETAR.hpp"
#include "Weather/TAF.hpp"
#include "Weather/METARParser.hpp"
#include "Weather/NOAAStore.hpp"
#include "time/BrokenDateTime.hpp"
#include "co/Task.hxx"
#include "lib/curl/Easy.hxx"
#include "lib/curl/Setup.hxx"
#include "lib/curl/CoRequest.hxx"
#include "net/http/Progress.hpp"
#include "LogFile.hpp"
#include "Profile/Profile.hpp"
#include "util/StringStrip.hxx"

static long long g_now = 0;
static std::map<std::string, std::pair<bool, std::string>> g_net;   // "m<code>" / "t<code>" -> (ok, Text)
static std::map<std::string, std::string> g_profile;
static int g_dummy = 0;

const char *Profile::Get(const char *key, const char *) noexcept {
  auto i = g_profile.find(key);
  return i == g_profile.end() ? nullptr : i->second.c_str();
}
void Profile::Set(const char *key, const char *value) noexcept { g_profile[key] = value; }

Co::Task<Curl::CoResponse> Curl::CoRequest(CurlGlobal &, CurlEasy &&easy) {
  const std::string &u = easy.url;
  const auto t = u.find(".TXT");
  const char kind = u.find("/metar/decoded/") != std::string::npos ? 'm' : 't';
  const std::string key = std::string(1, kind) + u.substr(t - 4, 4);
  auto i = g_net.find(key);
  if (i == g_net.end() || !i->second.first) throw std::runtime_error("HTTP error");
  return Curl::CoResponse{i->second.second};
}

// BrokenDateTime.cpp ohne assert (ToTimePoint prueft IsPlausible; die Auswertung liefert auch unplausible Werte)
#include "time/BrokenDateTime.cpp"
#define co_await Co::AwaitTag{} *
#define co_return return
#define NowUTC() FromUnixTime(g_now)
#include "Weather/NOAADownloader.cpp"
#include "Weather/NOAAUpdater.cpp"
#include "Weather/NOAAGlue.cpp"
#undef NowUTC
#undef co_await
#undef co_return

static std::string Txt(const std::string &s) {
  if (s == "-" || s == "N") return std::string();
  std::string r;
  for (size_t i = 0; i + 1 < s.size(); i += 2) r.push_back((char)strtoul(s.substr(i, 2).c_str(), nullptr, 16));
  return r;
}
static void HX(const std::string &s) { if (s.empty()) { printf("-"); return; } for (unsigned char c : s) printf("%02x", c); }
static void HV(const std::string &s) {
  if (s.size() <= 300) { HX(s); return; }
  uint64_t h = 1469598103934665603ULL; for (unsigned char c : s) { h ^= c; h *= 1099511628211ULL; }
  printf("L%zu:%016llx", s.size(), (unsigned long long)h);
}
static void D(double d) { if (d != d) { printf("nan"); return; } uint64_t u; memcpy(&u, &d, 8); printf("%016llx", (unsigned long long)u); }
static void SP() { printf(" "); }

static void DumpParsed(const ParsedMETAR &p) {
  HX(std::string(p.icao_code.c_str())); SP();
  printf("%u %u %u ", (unsigned)p.day_of_month, (unsigned)p.hour, (unsigned)p.minute);
  printf("%d%d%d%d%d%d%d ", (int)p.name_available, (int)p.qnh_available, (int)p.wind_available,
         (int)p.temperatures_available, (int)p.visibility_available, (int)p.location_available, (int)p.cavok);
  HX(std::string(p.name.c_str())); SP();
  D(p.qnh.GetHectoPascal()); SP();
  D(p.wind.bearing.Native()); SP(); D(p.wind.norm); SP();
  D(p.temperature); SP(); D(p.dew_point); SP();
  printf("%u ", p.visibility);
  D(p.location.longitude.Native()); SP(); D(p.location.latitude.Native());
}
static void DumpDT(const BrokenDateTime &d) {
  printf("%u.%u.%u/%u:%u:%u", (unsigned)d.year, (unsigned)d.month, (unsigned)d.day, (unsigned)d.hour, (unsigned)d.minute, (unsigned)d.second);
}
static void Dump(NOAAStore &st) {
  printf(" |");
  for (auto &i : st) {
    printf(" ["); HX(std::string(i.GetCodeT()));
    printf(":%d%d%d", (int)i.metar_available, (int)i.parsed_metar_available, (int)i.taf_available);
    if (i.metar_available) {
      printf(" M "); DumpDT(i.metar.last_update); SP(); HV(i.metar.content.c_str()); SP(); HV(i.metar.decoded.c_str());
    }
    if (i.parsed_metar_available) { printf(" P "); DumpParsed(i.parsed_metar); }
    if (i.taf_available) { printf(" T "); DumpDT(i.taf.last_update); SP(); HV(i.taf.content.c_str()); }
    printf("]");
  }
}

struct Run { CurlGlobal *curl = nullptr; ProgressListener progress; };

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream is(line);
    std::string cmd;
    if (!(is >> cmd)) { printf("\n"); continue; }
    if (cmd != "noaa") { printf("?\n"); continue; }
    std::string prof; int nops;
    is >> g_now >> prof >> nops;
    g_net.clear(); g_profile.clear();
    if (prof != "N") g_profile["WeatherStations"] = Txt(prof);
    NOAAStore st;
    noaa_store = &st;
    CurlGlobal *cg = reinterpret_cast<CurlGlobal *>(&g_dummy);
    ProgressListener pl;
    for (int k = 0; k < nops; k++) {
      std::string op; is >> op;
      printf("%s%s", k ? " # " : "", op.c_str());
      if (op == "loads") { std::string h; is >> h; printf(" %d", (int)st.LoadFromString(Txt(h).c_str())); }
      else if (op == "load") { printf(" %d", (int)st.LoadFromProfile()); }
      else if (op == "save") { st.SaveToProfile(); const char *v = Profile::Get("WeatherStations"); printf(" "); HX(std::string(v ? v : "")); }
      else if (op == "add") { std::string h; is >> h; std::string c = Txt(h); if (c.size() == 4 && NOAAStore::IsValidCode(c.c_str())) st.AddStation(c.c_str()); }
      else if (op == "net") { std::string t, c, ok, h; is >> t >> c >> ok >> h; g_net[t + Txt(c)] = {ok == "ok", Txt(h)}; }
      else if (op == "upd") {
        int idx; is >> idx; int n = 0; bool r = false;
        for (auto &i : st) { if (n++ == idx) { r = NOAAUpdater::Update(i, *cg, pl).take(); break; } }
        printf(" %d", (int)r);
      }
      else if (op == "updall") { printf(" %d", (int)NOAAUpdater::Update(st, *cg, pl).take()); }
      Dump(st);
    }
    printf("\n");
  }
  return 0;
}
