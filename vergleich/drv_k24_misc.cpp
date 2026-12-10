// Referenz-Treiber (Welle k24, Modul k24_misc): ORIGINAL BallastDumpManager.cpp (byte-gleiche Kopie in ref/k24_stub, damit die virtuelle Uhr greift) und Markers/Markers.cpp (MarkLocation schreibt in den Datenordner).
// Zeilen:  bal <mc_bits> <bugs_bits> <ballast_l_bits> <refmass_bits> <ratio_bits> <wing_bits> {A,t | B | E,0|1,t | U,t,dump}*
//          mark <jahr> <monat> <tag> <std> <min> <sek> <lon_bits> <lat_bits> [<anzahl Aufrufe>]
// Ausgabe: bal je Operation e<enabled> [r<ergebnis>] b<GetBallast bits> l<Litres bits> m<Gesamtmasse bits>; mark: Dateiinhalt hex.
//          Operationen, die das Original per assert verbietet (A bei laufend, B/U bei aus), werden uebersprungen ("-").
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <cstdlib>
#include <string>
#include <vector>
#include <iostream>
#include <unistd.h>
#include <sys/stat.h>
#include "k24_stub/BallastDumpManager.cpp"
#include <exception>
void LogError(std::exception_ptr) noexcept {}   // Fehlerpfad von MarkLocation: nur Protokoll, keine Ausgabe
#include "Markers/Markers.cpp"
#include "Engine/GlideSolvers/GlidePolar.hpp"

static std::vector<std::string> split(const std::string &s, char sep) {
  std::vector<std::string> v; std::string cur;
  for (char c : s) { if (c == sep) { v.push_back(cur); cur.clear(); } else cur.push_back(c); }
  v.push_back(cur); return v;
}
static double dbl(const std::string &h) { uint64_t u = strtoull(h.c_str(), nullptr, 16); double d; memcpy(&d, &u, 8); return d; }
static unsigned long long bits(double d) { uint64_t u; memcpy(&u, &d, 8); return u; }
static std::string ReadAll(const std::string &p) {
  std::string r; FILE *fp = fopen(p.c_str(), "rb"); if (!fp) return r;
  char buf[4096]; size_t n; while ((n = fread(buf, 1, sizeof buf, fp)) > 0) r.append(buf, n); fclose(fp); return r;
}

int main() {
  const char *td = getenv("TMPDIR"); if (!td || !*td) td = "/tmp";
  const std::string dir = std::string(td) + "/k24_ref_" + std::to_string((long)getpid());
  mkdir(dir.c_str(), 0700);
  SetPrimaryDataPath(Path(dir.c_str()));
  const std::string marks = dir + "/xcsoar-marks.txt";
  std::string line;
  while (std::getline(std::cin, line)) {
    auto t = split(line, ' ');
    if (t[0] == "bal" && t.size() >= 7) {
      GlidePolar gp(dbl(t[1]), dbl(t[2]), dbl(t[3]));
      gp.SetReferenceMass(dbl(t[4]), false);
      gp.SetBallastRatio(dbl(t[5]));
      gp.SetWingArea(dbl(t[6]));
      BallastDumpManager m;
      auto show = [&]() { printf("e%d b%016llx l%016llx m%016llx ", m.IsEnabled() ? 1 : 0, bits(gp.GetBallast()), bits(gp.GetBallastLitres()), bits(gp.GetTotalMass())); };
      for (size_t i = 7; i < t.size(); ++i) {
        auto f = split(t[i], ',');
        const char op = f[0][0];
        if (op == 'A') { if (m.IsEnabled()) { printf("- "); continue; } k24_virtual_now_ns = std::stoll(f[1]); m.Start(); show(); }
        else if (op == 'B') { if (!m.IsEnabled()) { printf("- "); continue; } m.Stop(); show(); }
        else if (op == 'E') { k24_virtual_now_ns = std::stoll(f[2]); m.SetEnabled(f[1] == "1"); show(); }
        else if (op == 'U') {
          if (!m.IsEnabled()) { printf("- "); continue; }
          k24_virtual_now_ns = std::stoll(f[1]);
          bool r = m.Update(gp, (unsigned)strtoul(f[2].c_str(), nullptr, 10));
          printf("r%d ", r ? 1 : 0); show();
        }
      }
      printf("\n");
    } else if (t[0] == "mark" && t.size() >= 9) {
      remove(marks.c_str());
      BrokenDateTime bt;
      bt.year = (uint16_t)atoi(t[1].c_str()); bt.month = (uint8_t)atoi(t[2].c_str()); bt.day = (uint8_t)atoi(t[3].c_str());
      bt.hour = (uint8_t)atoi(t[4].c_str()); bt.minute = (uint8_t)atoi(t[5].c_str()); bt.second = (uint8_t)atoi(t[6].c_str());
      GeoPoint gpnt(Angle::Degrees(dbl(t[7])), Angle::Degrees(dbl(t[8])));
      const int rep = t.size() > 9 ? atoi(t[9].c_str()) : 1;   // 2 = zweimal (Anhaengen)
      for (int r = 0; r < rep; ++r) MarkLocation(gpnt, bt);
      const std::string s = ReadAll(marks);
      if (s.empty()) printf("-"); else for (unsigned char c : s) printf("%02x", c);
      printf("\n");
    } else puts("BAD");
  }
  return 0;
}
