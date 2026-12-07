// Referenz-Treiber k19 (RASP): ruft die ORIGINAL-Quellen src/Weather/Rasp/RaspCache.cpp, Configured.cpp und
// RaspStore.cpp (per #include) auf. Karte/Raster, Profil und Zip-Zugriff sind Pruefstuetzen (ref/k19_stub).
// Textargumente = Hex ("-" = leer), Zahlen dezimal.
//   rc NAMEN BAD PARAM OPS   OPS: sH:M (SetTime) rH:M (Reload) z0/z1 (Zip fehlt) iLON:LAT (IsInside, Zehntelgrad) g (Stand)
//   cfg PROFIL NAMEN FEHLT   PROFIL "N" = nicht gesetzt
#include "Weather/Rasp/RaspStore.hpp"
#include "Weather/Rasp/RaspCache.hpp"
#include "Weather/Rasp/Configured.hpp"
#include "Weather/Rasp/RaspStyle.hpp"
#include "Terrain/RasterMap.hpp"
#include "Terrain/Loader.hpp"
#include "io/ZipArchive.hpp"
#include "LocalPath.hpp"
#include "LogFile.hpp"
#include "Profile/Profile.hpp"
#include "Profile/Keys.hpp"
#include "system/Path.hpp"
#include "time/BrokenTime.hpp"
#include "Geo/GeoPoint.hpp"
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <cstdlib>
#include <string>
#include <vector>
using namespace std;

#include "Weather/Rasp/RaspStore.cpp"
#include "Weather/Rasp/RaspCache.cpp"
#include "Weather/Rasp/Configured.cpp"

static string Txt(const string &s){
  if (s == "-") return string();
  string r; for (size_t i = 0; i + 1 < s.size(); i += 2) r.push_back((char)strtoul(s.substr(i, 2).c_str(), nullptr, 16));
  return r;
}
static void HX(const string &s){ if (s.empty()) { printf("-"); return; } for (unsigned char c : s) printf("%02x", c); }
static void HV(const string &s){
  if (s.size() <= 300) { HX(s); return; }
  uint64_t h = 1469598103934665603ULL; for (unsigned char c : s) { h ^= c; h *= 1099511628211ULL; }
  printf("L%zu:%016llx", s.size(), (unsigned long long)h);
}
static vector<string> split(const string &s, char sep){
  vector<string> v; string cur; for (char c : s) { if (c == sep) { v.push_back(cur); cur.clear(); } else cur.push_back(c); }
  v.push_back(cur); return v;
}
static void PStr(const char *p){ if (p == nullptr) printf("N"); else HV(string(p)); }
static void SetNames(const string &arg){
  zipstub_arch_names.clear();
  if (arg != "-") for (auto &s : split(arg, ',')) zipstub_arch_names.push_back(Txt(s));
}
static void DumpRasp(const RaspStore &r){
  printf("%u", r.GetItemCount());
  for (unsigned i = 0; i < r.GetItemCount(); ++i) {
    const auto &m = r.GetItemInfo(i);
    printf(" "); HX(string(m.name.c_str())); printf(":"); PStr(m.label); printf(":"); PStr(m.help); printf(":");
    for (unsigned k = 0; k < 24; ++k) {
      unsigned n = 0; for (unsigned b = 0; b < 4; ++b) if (m.times[4 * k + b]) n |= 1u << b;
      printf("%x", n);
    }
  }
}

int main(){
  string cmdline; int ch;
  while (true) {
    cmdline.clear();
    while ((ch = getchar()) != EOF && ch != '\n') cmdline.push_back((char)ch);
    if (ch == EOF && cmdline.empty()) break;
    vector<string> f = split(cmdline, ' ');
    if (f.empty() || f[0].empty()) continue;
    const string &c = f[0];
    printf("%s ", c.c_str());
    zipstub_arch_missing = false; k19_log_errors = 0; k19_projection_updates = 0; k19_bad_names.clear();
    k19_has_profile_path = false;
    if (c == "rc") {
      SetNames(f[1]);
      RaspStore store{AllocatedPath(Path("/k19rasp.zip"))};
      store.ScanAll();
      if (store.GetItemCount() == 0) { printf("0"); printf("\n"); continue; }
      unsigned par = (unsigned)strtoul(f[3].c_str(), nullptr, 10) % store.GetItemCount();
      if (f[2] != "-")
        for (auto &s : split(f[2], ',')) {
          char buf[MAX_PATH];
          RaspStore::WeatherFilename(buf, Path(store.GetItemInfo(par).name), (unsigned)strtoul(s.c_str(), nullptr, 10));
          k19_bad_names.push_back(buf);
        }
      RaspCache cache(store, par);
      OperationEnvironment env;
      printf("%u ", cache.GetParameter());
      for (auto &op : split(f[4], ',')) {
        if (op.empty()) continue;
        auto a = split(op.substr(1), ':');
        switch (op[0]) {
        case 's': cache.SetTime(BrokenTime((unsigned)atoi(a[0].c_str()), (unsigned)atoi(a[1].c_str()), 0)); printf("s "); break;
        case 'r': try { cache.Reload(BrokenTime((unsigned)atoi(a[0].c_str()), (unsigned)atoi(a[1].c_str()), 0), env); } catch (...) { printf("rX "); break; }
          printf("r:%s ", cache.GetMap() == nullptr ? "N" : "M"); if (cache.GetMap()) HX(cache.GetMap()->Name()); printf(" "); break;
        case 'z': zipstub_arch_missing = a[0] == "1"; break;
        case 'i': { GeoPoint p(Angle::Degrees(atoi(a[0].c_str()) / 10.0), Angle::Degrees(atoi(a[1].c_str()) / 10.0));
          printf("i%d ", (int)cache.IsInside(p)); break; }
        case 'g': { BrokenTime t = cache.GetTime(); printf("t%u:%u:%u ", (unsigned)t.hour, (unsigned)t.minute, (unsigned)t.second); break; }
        }
      }
      HX(cache.GetMapName()); printf(" "); HV(cache.GetMapLabel());
      printf(" p%u l%d u%d", cache.GetParameter(), k19_log_errors, k19_projection_updates);
    } else if (c == "cfg") {
      SetNames(f[2]); zipstub_arch_missing = f[3] != "0";
      if (f[1] != "N") { k19_has_profile_path = true; k19_profile_path = Txt(f[1]); }
      auto rasp = LoadConfiguredRasp();
      DumpRasp(*rasp); printf(" l%d ", k19_log_errors); HV(zipstub_arch_last);
      zipstub_arch_missing = false;
    }
    printf("\n");
  }
  return 0;
}
