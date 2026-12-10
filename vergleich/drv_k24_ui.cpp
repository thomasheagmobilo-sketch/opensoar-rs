// Referenz-Treiber (Welle k24, Modul k24_ui): ORIGINAL UIUtil/GestureManager.cpp, TrackingGestureManager.cpp, KineticManager.cpp.
// Die Uhr ist virtuell (ref/k24_stub/time/PeriodClock.hpp): die Zeit kommt als Eingabe in Nanosekunden.
// Zeilen:  ui g|t {S,x,y,thr | U,x,y | F}*        (erste Operation immer S)
//          kin <stopping_ms> {D,x,t | M,x,t | U,x,t | P,t}*     (erst D, dann vor jedem P ein U)
// Ausgabe: je Operation ein Wort; ui: S -> s, U -> 0|1, F -> Geste hex | -; am Ende Geste und (t) Punkte.
//          kin: D/M -> l<last> v<bits>; U/P -> e<end> l<last> v<bits> s<steady> (P zusaetzlich p<pos> vor s)
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <cstdlib>
#include <string>
#include <vector>
#include <iostream>
#include <sstream>
#include "UIUtil/GestureManager.cpp"
#include "UIUtil/TrackingGestureManager.cpp"
#include "UIUtil/KineticManager.cpp"

static std::vector<std::string> split(const std::string &s, char sep) {
  std::vector<std::string> v; std::string cur;
  for (char c : s) { if (c == sep) { v.push_back(cur); cur.clear(); } else cur.push_back(c); }
  v.push_back(cur); return v;
}
static void hx(const char *g) {
  if (!g) { printf("-"); return; }
  if (!*g) { printf("(leer)"); return; }
  for (const char *p = g; *p; ++p) printf("%02x", (unsigned char)*p);
}
static uint64_t bits(double d) { uint64_t u; memcpy(&u, &d, 8); return u; }

int main() {
  setvbuf(stdout, nullptr, _IOLBF, 0);
  std::string line;
  while (std::getline(std::cin, line)) {
    auto t = split(line, ' ');
    if (t.size() < 2) { puts("BAD"); continue; }
    if (t[0] == "ui") {
      const bool tr = t[1] == "t";
      GestureManager g; TrackingGestureManager tg;
      for (size_t i = 2; i < t.size(); ++i) {
        auto f = split(t[i], ',');
        const char op = f[0][0];
        if (op == 'S') {
          PixelPoint p{atoi(f[1].c_str()), atoi(f[2].c_str())}; int thr = atoi(f[3].c_str());
          if (tr) tg.Start(p, thr); else g.Start(p, thr);
          printf("s ");
        } else if (op == 'U') {
          PixelPoint p{atoi(f[1].c_str()), atoi(f[2].c_str())};
          bool r = tr ? tg.Update(p) : g.Update(p);
          printf("%d ", r ? 1 : 0);
        } else if (op == 'F') {
          hx(tr ? tg.Finish() : g.Finish()); printf(" ");
        }
      }
      printf("G="); hx(tr ? tg.GetGesture() : g.GetGesture());
      if (tr) {
        printf(" H%d P%zu", tg.HasPoints() ? 1 : 0, tg.GetPoints().size());
        for (auto &p : tg.GetPoints()) printf(" %d,%d", p.x, p.y);
      }
      printf("\n");
    } else if (t[0] == "kin") {
      KineticManager k(FloatDuration(std::stoll(t[1]) / 1000.0));
      for (size_t i = 2; i < t.size(); ++i) {
        auto f = split(t[i], ',');
        const char op = f[0][0];
        if (op == 'P') {
          k24_virtual_now_ns = std::stoll(f[1]);
          int pos = k.GetPosition();
          printf("e%d l%d v%016llx p%d s%d ", (int)k.end, (int)k.last, (unsigned long long)bits(k.v), pos, k.IsSteady() ? 1 : 0);
          continue;
        }
        k24_virtual_now_ns = std::stoll(f[2]);
        int x = atoi(f[1].c_str());
        if (op == 'D') { k.MouseDown(x); printf("l%d v%016llx ", (int)k.last, (unsigned long long)bits(k.v)); }
        else if (op == 'M') { k.MouseMove(x); printf("l%d v%016llx ", (int)k.last, (unsigned long long)bits(k.v)); }
        else if (op == 'U') { k.MouseUp(x); printf("e%d l%d v%016llx s%d ", (int)k.end, (int)k.last, (unsigned long long)bits(k.v), k.IsSteady() ? 1 : 0); }
      }
      printf("\n");
    } else puts("BAD");
  }
  return 0;
}
