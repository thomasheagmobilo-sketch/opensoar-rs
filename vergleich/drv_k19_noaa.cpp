// Referenz-Treiber k19 (NOAADownloader): ruft die ORIGINAL-Quelle src/Weather/NOAADownloader.cpp (per #include)
// auf. Netz (Curl/Co::Task) = Aufzeichnungsstuetzen in ref/k19_stub (der Antworttext kommt vom Treiber), die Uhr ist
// fest (g_now, Unix-Sekunden). Textargumente = Hex ("-" = leer), Zahlen dezimal.
#include "Weather/NOAADownloader.hpp"
#include "Weather/METAR.hpp"
#include "Weather/TAF.hpp"
#include "net/http/Progress.hpp"
#include "lib/curl/Easy.hxx"
#include "lib/curl/CoRequest.hxx"
#include "lib/curl/Setup.hxx"
#include "co/Task.hxx"
#include "util/StringStrip.hxx"
#include "time/BrokenDateTime.hpp"
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <cstdlib>
#include <string>
#include <vector>
#include <stdexcept>
using namespace std;

static long long g_now = 0;
// Release-Semantik (Android): assert(IsPlausible()) in ToTimePoint entfaellt -> BrokenDateTime.cpp mit ref/noassert im Treiber
#include "time/BrokenDateTime.cpp"
#define NowUTC() FromUnixTime(g_now)
#include "Weather/NOAADownloader.cpp"
#undef NowUTC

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
static void DT(const BrokenDateTime &d){
  printf("%d %d %d %d %d %d", (int)d.year, (int)d.month, (int)d.day, (int)d.hour, (int)d.minute, (int)d.second);
}

typedef Co::Task<METAR> (*FM)(const char *, CurlGlobal &, ProgressListener &);
typedef Co::Task<TAF> (*FT)(const char *, CurlGlobal &, ProgressListener &);
typedef const char *(*FP)(const char *, BrokenDateTime &);
typedef bool (*FD)(const char *, BrokenDateTime &);
static FM volatile fm = NOAADownloader::DownloadMETAR;
static FT volatile ft = NOAADownloader::DownloadTAF;
static FP volatile fp = NOAADownloader::ParseDateTime;
static FD volatile fd = NOAADownloader::ParseDecodedDateTime;

static void Pre(BrokenDateTime &d){ memset(&d, 0, sizeof(d)); d.year = 1111; d.month = 11; d.day = 11; d.hour = 11; d.minute = 11; d.second = 11; }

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
    if (c == "metar" || c == "taf") {
      // metar jetzt code body [netzfehler]
      g_now = atoll(f[1].c_str());
      string code = Txt(f[2]); k19_body = Txt(f[3]); k19_net_fail = f.size() > 4 && f[4] == "1"; k19_rec.clear();
      CurlGlobal cg; ProgressListener pl;
      try {
        if (c == "metar") {
          METAR m; memset(&m, 0, sizeof(m));
          m = fm(code.c_str(), cg, pl).Get();
          printf("OK "); DT(m.last_update); printf(" "); HV(string(m.content.c_str())); printf(" "); HV(string(m.decoded.c_str()));
        } else {
          TAF t = ft(code.c_str(), cg, pl).Get();
          printf("OK "); DT(t.last_update); printf(" "); HV(string(t.content.c_str()));
        }
      } catch (const std::exception &e) { printf("E "); HX(string(e.what())); }
      printf(" | "); for (auto &r : k19_rec) { HV(r); printf(";"); }
    } else if (c == "pdt") {
      // pdt body
      string b = Txt(f[1]); BrokenDateTime d; Pre(d);
      const char *q = fp(b.c_str(), d);
      printf("%d ", (int)(q - b.c_str())); DT(d);
    } else if (c == "pdd") {
      string b = Txt(f[1]); BrokenDateTime d; Pre(d);
      bool r = fd(b.c_str(), d);
      printf("%d ", (int)r); DT(d);
    }
    printf("\n");
  }
  return 0;
}
