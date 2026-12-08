// Referenz-Treiber k22 (Text/System): ruft die ORIGINAL-Quellen src/util/EscapeBackslash.cpp und
// src/system/SystemLoad.cpp (per #include) auf. Die Pfadangabe "/proc/stat" wird auf eine Testdatei umgeleitet.
// Zeilen (Textargumente = Hex, "-" = leer):
//   esc TEXT            UnescapeBackslash -> Hex des Ergebnisses
//   load INHALT|M|D     SystemLoadCPU mit Dateiinhalt (M = Datei fehlt, D = Pfad ist ein Verzeichnis) -> "N" oder Prozentzahl
#include <algorithm>
#include <optional>
#include <string>
#include <string_view>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <cstdint>
#include <unistd.h>
#include <sys/stat.h>
#include "util/OptionalPercent.hxx"
#include "system/FileUtil.hpp"
#include "system/Path.hpp"
#include "system/SystemLoad.hpp"
#include "util/EscapeBackslash.hpp"

// Linux-Zweig von SystemLoad.cpp auch auf dem Mac
#define PN_LINUX_AN
#include "plattform_nachstellen.h"
static std::string g_stat_file;
#define Path(x) Path(g_stat_file.c_str())
#include "system/SystemLoad.cpp"
#undef Path
#include "util/EscapeBackslash.cpp"

static std::string Txt(const std::string &s){
  if (s == "-") return std::string();
  std::string r; for (size_t i = 0; i + 1 < s.size(); i += 2) r.push_back((char)strtoul(s.substr(i, 2).c_str(), nullptr, 16));
  return r;
}
static void HX(const std::string &s){ if (s.empty()) { printf("-"); return; } for (unsigned char c : s) printf("%02x", c); }

int main() {
  const char *td = getenv("TMPDIR"); std::string dir = td && *td ? td : "/tmp";
  std::string file = dir + "/k22_stat." + std::to_string((long)getpid());
  char cmd[16], arg[8192];
  while (scanf("%15s %8191s", cmd, arg) == 2) {
    if (!strcmp(cmd, "esc")) {
      std::string in = Txt(arg);
      char *r = (char *)UnescapeBackslash(std::string_view(in));
      HX(std::string(r)); puts(""); free(r);
    } else if (!strcmp(cmd, "load")) {
      std::string a = arg;
      if (a == "M") { g_stat_file = file + ".fehlt"; }
      else if (a == "D") { g_stat_file = dir; }
      else {
        g_stat_file = file; std::string c = Txt(a);
        FILE *f = fopen(file.c_str(), "wb"); if (c.size()) fwrite(c.data(), 1, c.size(), f); fclose(f);
      }
      OptionalPercent p = SystemLoadCPU();
      if (p) printf("%u\n", (unsigned)*p); else puts("N");
    }
  }
  unlink(file.c_str());
  return 0;
}
