// Referenz-Treiber k19 (PCMet): ruft die ORIGINAL-Quellen src/Weather/PCMet/Images.cpp und Overlays.cpp (per #include)
// auf. Netz = Aufzeichnungsstuetzen (ref/k19_stub), Dateisystem echt (Cache-Ordner $TMPDIR/k19c, Dateien mit
// vorgegebenem mtime). Textargumente = Hex ("-" = leer), Zahlen dezimal.
#include "Weather/PCMet/Images.hpp"
#include "Weather/PCMet/Overlays.hpp"
#include "Weather/PCMet/Settings.hpp"
#include "net/http/CoDownload.hpp"
#include "net/http/Progress.hpp"
#include "lib/curl/CoRequest.hxx"
#include "lib/curl/Setup.hxx"
#include "LocalPath.hpp"
#include "system/FileUtil.hpp"
#include "util/StringSplit.hxx"
#include "ui/canvas/Bitmap.hpp"
#include "Job/Runner.hpp"
#include "co/Task.hxx"
#include "util/StaticString.hxx"
#include "util/Macros.hpp"
#include "time/BrokenDateTime.hpp"
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <cstdlib>
#include <string>
#include <vector>
#include <stdexcept>
#include <sys/stat.h>
#include <sys/time.h>
#include <unistd.h>
#include <fcntl.h>
using namespace std;

#include "Weather/PCMet/Images.cpp"
#include "Weather/PCMet/Overlays.cpp"

static string Txt(const string &s){
  if (s == "-") return string();
  string r; for (size_t i = 0; i + 1 < s.size(); i += 2) r.push_back((char)strtoul(s.substr(i, 2).c_str(), nullptr, 16));
  return r;
}
static string HXs(const string &s){ if (s.empty()) return "-"; string o; char b[4]; for (unsigned char c : s) { snprintf(b, sizeof b, "%02x", c); o += b; } return o; }
static string HVs(const string &s){
  if (s.size() <= 300) return HXs(s);
  uint64_t h = 1469598103934665603ULL; for (unsigned char c : s) { h ^= c; h *= 1099511628211ULL; }
  char b[64]; snprintf(b, sizeof b, "L%zu:%016llx", s.size(), (unsigned long long)h); return b;
}
static vector<string> split(const string &s, char sep){
  vector<string> v; string cur; for (char c : s) { if (c == sep) { v.push_back(cur); cur.clear(); } else cur.push_back(c); }
  v.push_back(cur); return v;
}
// Cache-Ordner im Pfad durch "@" ersetzen
static string g_cache;
static string Rel(string s){ size_t p = s.find(g_cache); if (p != string::npos) s.replace(p, g_cache.size(), "@"); return s; }

// Dateien anlegen: Name -> (Art, mtime-Versatz). Aufraeumen: nur diese Namen, dann der Ordner.
struct Made { string name; bool dir; };
static vector<Made> g_made;
static void MakeCache(){
  const char *t = getenv("TMPDIR"); g_cache = string(t ? t : "/tmp") + "/k19c"; k19_cachedir = g_cache;
  mkdir(g_cache.c_str(), 0755);
}
static bool SafeName(const string &n){ return !n.empty() && n.find('/') == string::npos && n != "." && n != ".." && n.find('\0') == string::npos; }
static void MakeFile(const string &name, bool dir, long off){
  if (!SafeName(name)) return;
  string p = g_cache + "/" + name;
  if (dir) { mkdir(p.c_str(), 0755); }
  else { int fd = open(p.c_str(), O_CREAT | O_WRONLY, 0644); if (fd >= 0) close(fd); }
  if (!dir) {
    struct timeval tv[2]; struct timeval n; gettimeofday(&n, nullptr);
    tv[0].tv_sec = tv[1].tv_sec = n.tv_sec + off; tv[0].tv_usec = tv[1].tv_usec = 0;
    utimes(p.c_str(), tv);
  }
  g_made.push_back({name, dir});
}
static void CleanCache(){
  for (auto &m : g_made) { string p = g_cache + "/" + m.name; if (m.dir) rmdir(p.c_str()); else unlink(p.c_str()); }
  g_made.clear(); rmdir(g_cache.c_str());
}
// Zusatz-Dateien, die DownloadToFile nicht anlegt - nur fuer Img: vorhandene Namen
static void Exists(const string &arg){
  if (arg == "-") return;
  for (auto &s : split(arg, ',')) { bool d = s.size() > 2 && s.compare(s.size() - 2, 2, "+d") == 0; MakeFile(Txt(d ? s.substr(0, s.size() - 2) : s), d, -100); }
}

typedef Co::Task<AllocatedPath> (*FI)(const char *, const char *, const PCMetSettings &, CurlGlobal &, ProgressListener &);
typedef Co::Task<PCMet::Overlay> (*FO)(const PCMet::OverlayInfo &, BrokenDateTime, const PCMetSettings &, CurlGlobal &, ProgressListener &);
typedef std::list<PCMet::OverlayInfo> (*FC)();
static FI volatile fi = PCMet::DownloadLatestImage;
static FO volatile fo = PCMet::DownloadOverlay;
static FC volatile fc = PCMet::CollectOverlays;

static void Dump(){ printf(" | "); for (auto &r : k19_rec) printf("%s;", HVs(Rel(r)).c_str()); }
static void DT(const BrokenDateTime &d){ printf("%d %d %d %d %d %d", (int)d.year, (int)d.month, (int)d.day, (int)d.hour, (int)d.minute, (int)d.second); }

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
    MakeCache(); k19_rec.clear();
    CurlGlobal cg; ProgressListener pl;
    if (c == "img") {
      // img TYP AREA WUSER WPASS BODY NETFAIL DLFAIL VORHANDEN
      string type = Txt(f[1]), area = Txt(f[2]);
      PCMetSettings st; st.SetDefaults(); st.www_credentials.username.assign(Txt(f[3])); st.www_credentials.password.assign(Txt(f[4]));
      k19_body = Txt(f[5]); k19_net_fail = f[6] == "1"; Net::k19_dl_fail = f[7] == "1"; Exists(f[8]);
      try {
        AllocatedPath p = fi(type.c_str(), area.c_str(), st, cg, pl).Get();
        printf("OK %s", HVs(Rel(p.c_str())).c_str());
      } catch (const std::exception &e) { printf("E %s", HXs(e.what()).c_str()); }
      Dump();
    } else if (c == "ovl") {
      // ovl STUFE SCHRITT GEBIET Y M D H FUSER FPASS DLFAIL
      PCMet::OverlayInfo info; info.type = PCMet::OverlayInfo::Type::VERTICAL;
      info.area = (PCMet::OverlayInfo::Area)atoi(f[3].c_str()); info.level = strtoul(f[1].c_str(), nullptr, 10); info.step = strtoul(f[2].c_str(), nullptr, 10);
      BrokenDateTime now; memset(&now, 0, sizeof now);
      now.year = atoi(f[4].c_str()); now.month = atoi(f[5].c_str()); now.day = atoi(f[6].c_str()); now.hour = atoi(f[7].c_str()); now.minute = 0; now.second = 0; now.day_of_week = -1;
      PCMetSettings st; st.SetDefaults(); st.ftp_credentials.username.assign(Txt(f[8])); st.ftp_credentials.password.assign(Txt(f[9]));
      Net::k19_dl_fail = f[10] == "1";
      try {
        PCMet::Overlay o = fo(info, now, st, cg, pl).Get();
        printf("OK "); DT(o.run_time); printf(" "); DT(o.valid_time); printf(" %s", HVs(Rel(o.path.c_str())).c_str());
      } catch (const std::exception &e) { printf("E %s", HXs(e.what()).c_str()); }
      Dump();
    } else if (c == "ovc") {
      // ovc NAME:ART:VERSATZ,...   (ART f = Datei, d = Ordner)
      if (f[1] != "-") for (auto &s : split(f[1], ',')) { auto q = split(s, ':'); MakeFile(Txt(q[0]), q[1] == "d", atol(q[2].c_str())); }
      auto list = fc();
      for (auto &i : list) {
        printf("%d:%u:%u:%s:%s ", (int)i.area, i.level, i.step, HXs(i.label).c_str(), i.path == nullptr ? "N" : HVs(Rel(i.path.c_str())).c_str());
      }
    }
    CleanCache();
    printf("\n");
  }
  return 0;
}
