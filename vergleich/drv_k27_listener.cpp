// Referenz-Treiber k27_listener: ORIGINAL Blackboard/LiveBlackboard.cpp, InterfaceBlackboard.cpp, BlackboardListener.cpp,
// ProxyBlackboardListener.cpp, RateLimitedBlackboardListener.cpp, ScopeGPSListener.cpp, ScopeCalculatedListener.cpp (+ RateLimiter.cpp
// aus ref/k27_stub mit virtueller Uhr/Timer). Eine Eingabezeile = ein Fall (Zustand je Zeile neu), Operationen durch ';'.
// Ausgabe je Operation: "[Ereignisse] Zustand". Doubles als Hex-Bitmuster.
#include <new>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <iostream>
#include <memory>
#include <sstream>
#include <string>
#include <vector>

#include "ui/event/Timer.hpp"
std::int64_t k27_fake_now_ns = 1000000000;   /* muss > 0 sein (PeriodClock::IsDefined) */
std::vector<UI::Timer *> k27_timers;

#include "Blackboard/BlackboardListener.cpp"
#include "Blackboard/LiveBlackboard.cpp"
#include "Blackboard/InterfaceBlackboard.cpp"
#include "Blackboard/ProxyBlackboardListener.cpp"
#include "RateLimiter.cpp"
#include "Blackboard/RateLimitedBlackboardListener.cpp"
#include "Blackboard/ScopeGPSListener.cpp"
#include "Blackboard/ScopeCalculatedListener.cpp"

using namespace std;
static double DB(const string &s) { uint64_t u = strtoull(s.c_str(), nullptr, 16); double x; memcpy(&x, &u, 8); return x; }
static string HX(double d) { uint64_t u; memcpy(&u, &d, 8); char b[20]; snprintf(b, sizeof b, "%016llx", (unsigned long long)u); return b; }
static vector<string> split(const string &s, char c) { vector<string> r; string t; istringstream is(s); while (getline(is, t, c)) r.push_back(t); return r; }
static vector<string> words(const string &s) { vector<string> r; istringstream is(s); string t; while (is >> t) r.push_back(t); return r; }

static string EV;
struct Rec : NullBlackboardListener {
  int id;
  explicit Rec(int i) : id(i) {}
  void OnGPSUpdate(const MoreData &b) override { EV += "R" + to_string(id) + ":G:" + HX(b.location.latitude.Native()) + "," + HX(b.time.ToDuration().count()) + "," + HX(b.gps_altitude) + " "; }
  void OnCalculatedUpdate(const MoreData &b, const DerivedInfo &c) override { EV += "R" + to_string(id) + ":C:" + (c.flight.flying ? "1" : "0") + "," + HX(b.gps_altitude) + " "; }
  void OnComputerSettingsUpdate(const ComputerSettings &s) override { EV += "R" + to_string(id) + ":S:" + to_string((int)s.average_eff_time) + "," + (s.wind.circling_wind ? "1" : "0") + " "; }
  void OnUISettingsUpdate(const UISettings &s) override { EV += "R" + to_string(id) + ":U:" + to_string((unsigned)s.menu_timeout.count()) + "," + to_string(s.scale) + "," + to_string(s.custom_dpi) + "," + (s.enable_airspace_warning_dialog ? "1" : "0") + (s.show_menu_button ? "1" : "0") + (s.show_zoom_button ? "1" : "0") + "," + to_string(s.GetPercentScale()) + " "; }
};

static void advance(int64_t target) {
  for (;;) {
    UI::Timer *best = nullptr;
    for (UI::Timer *t : k27_timers) if (t->pending && t->due_ns <= target && (!best || t->due_ns < best->due_ns)) best = t;
    if (!best) break;
    if (best->due_ns > k27_fake_now_ns) k27_fake_now_ns = best->due_ns;
    best->Fire();
  }
  if (target > k27_fake_now_ns) k27_fake_now_ns = target;
}

int main() {
  string line;
  while (getline(cin, line)) {
    k27_fake_now_ns = 1000000000;
    string out;
    {
      /* Speicher nullen (Rust: zeroed()); Original-Konstruktor laesst Teile uninitialisiert */
      InterfaceBlackboard &bb = *new (calloc(1, sizeof(InterfaceBlackboard))) InterfaceBlackboard();
      Rec *rec[4]; bool rreg[4] = {false, false, false, false};
      for (int i = 0; i < 4; ++i) rec[i] = new Rec(i);
      ProxyBlackboardListener *px[2] = {nullptr, nullptr};
      RateLimitedBlackboardListener *rl[2] = {nullptr, nullptr};
      unique_ptr<ScopeGPSListener> sg[2];
      unique_ptr<ScopeCalculatedListener> sc[2];
      MoreData md; DerivedInfo dd; CommonStats cs;
      memset((void *)&md, 0, sizeof md); memset((void *)&dd, 0, sizeof dd); memset((void *)&cs, 0, sizeof cs);
      for (const string &opl : split(line, ';')) {
        vector<string> t = words(opl);
        if (t.empty()) continue;
        const string &op = t[0];
        EV.clear();
        auto I = [&](int k) { return atoi(t[k].c_str()); };
        if (op == "ar") { int k = I(1); if (!rreg[k]) { bb.AddListener(*rec[k]); rreg[k] = true; } }
        else if (op == "rr") { int k = I(1); if (rreg[k]) { bb.RemoveListener(*rec[k]); rreg[k] = false; } }
        else if (op == "ap") { int i = I(1); if (!px[i]) { px[i] = new ProxyBlackboardListener(*rec[I(2)]); bb.AddListener(*px[i]); } }
        else if (op == "rp") { int i = I(1); if (px[i]) { bb.RemoveListener(*px[i]); delete px[i]; px[i] = nullptr; } }
        else if (op == "al") { int i = I(1); if (!rl[i]) { rl[i] = new RateLimitedBlackboardListener(*rec[I(2)], chrono::steady_clock::duration(I(3)), chrono::steady_clock::duration(I(4))); bb.AddListener(*rl[i]); } }
        else if (op == "rl") { int i = I(1); if (rl[i]) { bb.RemoveListener(*rl[i]); delete rl[i]; rl[i] = nullptr; } }
        else if (op == "cancel") { int i = I(1); if (rl[i]) rl[i]->Cancel(); }
        else if (op == "sg") { int i = I(1); if (!sg[i]) sg[i] = make_unique<ScopeGPSListener>(bb, [i](const MoreData &b) { EV += "SG" + to_string(i) + ":" + HX(b.gps_altitude) + " "; }); }
        else if (op == "dsg") { sg[I(1)].reset(); }
        else if (op == "sc") { int i = I(1); if (!sc[i]) sc[i] = make_unique<ScopeCalculatedListener>(bb, [i](const MoreData &b, const DerivedInfo &c) { EV += "SC" + to_string(i) + ":" + HX(b.gps_altitude) + "," + (c.flight.flying ? "1" : "0") + " "; }); }
        else if (op == "dsc") { sc[I(1)].reset(); }
        else if (op == "gps") { md.location.latitude = Angle::Native(DB(t[1])); md.time = TimeStamp{FloatDuration{DB(t[2])}}; md.gps_altitude = DB(t[3]); bb.ReadBlackboardBasic(md); bb.BroadcastGPSUpdate(); }
        else if (op == "calc") { dd.flight.flying = I(1) != 0; bb.ReadBlackboardCalculated(dd); bb.BroadcastCalculatedUpdate(); }
        else if (op == "common") { cs.landable_reachable = I(1) != 0; cs.active_has_next = I(2) != 0; bb.ReadCommonStats(cs); }
        else if (op == "cset") { bb.SetComputerSettings().average_eff_time = (AverageEffTime)I(1); bb.SetComputerSettings().wind.circling_wind = I(2) != 0; bb.BroadcastComputerSettingsUpdate(); }
        else if (op == "readcs") { ComputerSettings s; memset((void *)&s, 0, sizeof s); s.average_eff_time = (AverageEffTime)I(1); s.wind.circling_wind = I(2) != 0; bb.ReadComputerSettings(s); }
        else if (op == "uiset") { UISettings &u = bb.SetUISettings(); u.menu_timeout = chrono::duration<unsigned>(I(1)); u.scale = I(2); u.custom_dpi = I(3); u.enable_airspace_warning_dialog = I(4) != 0; u.show_menu_button = I(5) != 0; u.show_zoom_button = I(6) != 0; bb.BroadcastUISettingsUpdate(); }
        else if (op == "adv") { advance(k27_fake_now_ns + atoll(t[1].c_str())); }
        out += "[" + EV + "] now=" + to_string(k27_fake_now_ns - 1000000000) + " B" + HX(bb.Basic().gps_altitude) + "," + HX(bb.Basic().location.latitude.Native()) + " C" + (bb.Calculated().flight.flying ? "1" : "0") + (bb.Calculated().common_stats.landable_reachable ? "1" : "0") + (bb.Calculated().common_stats.active_has_next ? "1" : "0") + " S" + to_string((int)bb.GetComputerSettings().average_eff_time) + (bb.GetComputerSettings().wind.circling_wind ? "1" : "0") + " U" + to_string(bb.GetUISettings().scale) + " T";
        for (int i = 0; i < 2; ++i) out += string(" ") + (rl[i] ? "1" : "0");
        out += " ;";
      }
      // Aufraeumen wie im Original: Scope-Listener melden sich ab, uebrige Objekte werden freigegeben
      sg[0].reset(); sg[1].reset(); sc[0].reset(); sc[1].reset();
      for (int i = 0; i < 2; ++i) { if (px[i]) { bb.RemoveListener(*px[i]); delete px[i]; } if (rl[i]) { bb.RemoveListener(*rl[i]); delete rl[i]; } }
      for (int i = 0; i < 4; ++i) { if (rreg[i]) bb.RemoveListener(*rec[i]); delete rec[i]; }
    }
    printf("%s\n", out.c_str());
  }
  return 0;
}
