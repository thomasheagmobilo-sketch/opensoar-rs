// Referenz-Treiber k2d_polyline: ruft Task/PolylineDecoder.cpp (Original) auf.
// Zeilen: "int|geo|lonlat|decode <hex der Bytes>"; Ausgabe: OK ... oder EX <Text>.
#include "Task/PolylineDecoder.hpp"
#include "Geo/GeoPoint.hpp"
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <cstdlib>
#include <iostream>
#include <stdexcept>
#include <string>
#include <vector>
using namespace std;
static void D(double d){ uint64_t u; memcpy(&u, &d, 8); printf("%016llx", (unsigned long long)u); }
static string Txt(const string &s){
  if (s == "-") return string();
  string r; for (size_t i = 0; i + 1 < s.size(); i += 2) r.push_back((char)strtoul(s.substr(i, 2).c_str(), nullptr, 16));
  return r;
}
static void P(const GeoPoint &g){ D(g.longitude.Native()); printf(","); D(g.latitude.Native()); }
int main() {
  string line;
  while (getline(cin, line)) {
    size_t sp = line.find(' '); string cmd = line.substr(0, sp); string arg = sp == string::npos ? "-" : line.substr(sp + 1);
    string data = Txt(arg); string_view sv(data);
    try {
      if (cmd == "int") { auto v = ReadPolylineInt(sv); printf("OK %lld rest=%zu", (long long)v, sv.size()); }
      else if (cmd == "geo") { auto g = ReadPolylineGeoPoint(sv); printf("OK "); P(g); printf(" rest=%zu", sv.size()); }
      else if (cmd == "lonlat") { auto g = ReadPolylineLonLat(sv); printf("OK "); P(g); printf(" rest=%zu", sv.size()); }
      else if (cmd == "decode") { auto v = DecodePolyline(sv); printf("OK %zu", v.size()); for (auto &g : v) { printf(" "); P(g); } }
      else printf("?");
    } catch (const std::exception &e) { printf("EX %s", e.what()); }
    printf("\n");
  }
}
