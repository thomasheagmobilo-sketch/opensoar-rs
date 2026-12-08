// Referenz-Treiber k27_taskobs: ORIGINAL Input/TaskEventObserver.cpp und Input/InputQueue.cpp. TaskManager, AlternateList und Waypoint sind
// Attrappen (ref/k27_in_stub/Engine, nur die Kennung des ersten Ausweichziels zaehlt); die Verarbeitung der Ereignisse
// (processNmea_real/processGlideComputer_real) wird aufgezeichnet.
// Befehle: obs (neuer Beobachter) | alts <id>... (Liste, leer = keine) | check | do | clr
#include <string>
#include <string_view>
#include <mutex>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <iostream>
#include <vector>
#include "Input/InputEvents.hpp"
#include "Engine/Task/TaskManager.hpp"

using namespace std;
static string g_calls;
AlternateList k27_alts;
bool InMainThread() { return true; }
bool InputEvents::processNmea_real(unsigned key) noexcept { g_calls += " n" + to_string((int)key); return true; }
bool InputEvents::processGlideComputer_real(unsigned id) noexcept { g_calls += " g" + to_string((int)id); return true; }
#include "Input/InputQueue.cpp"
#include "Input/TaskEventObserver.cpp"

int main() {
  string line;
  static Waypoint wps[64];
  TaskEventObserver *obs = new TaskEventObserver();
  TaskManager tm;
  void (*volatile do_fn)() = &InputEvents::DoQueuedEvents;
  void (*volatile clr_fn)() = &InputEvents::ClearQueues;
  while (getline(cin, line)) {
    vector<string> t; { size_t p = 0; while (p <= line.size()) { size_t q = line.find(' ', p); if (q == string::npos) q = line.size(); t.push_back(line.substr(p, q - p)); p = q + 1; } }
    g_calls.clear();
    const string &op = t[0];
    if (op == "obs") { delete obs; obs = new TaskEventObserver(); }
    else if (op == "alts") {
      k27_alts.clear();
      for (size_t i = 1; i < t.size() && i <= 60; i++) { if (t[i].empty()) continue; wps[i].id = (unsigned)strtoul(t[i].c_str(), nullptr, 10); k27_alts.push_back(AlternatePoint{&wps[i]}); }
    }
    else if (op == "check") obs->Check(tm);
    else if (op == "do") do_fn();
    else if (op == "clr") clr_fn();
    printf("O%s |", g_calls.c_str());
    for (unsigned i = 0; i < MAX_GCE_QUEUE; i++) printf(" %d", GCE_Queue[i]);
    printf(" |");
    for (unsigned i = 0; i < MAX_NMEA_QUEUE; i++) printf(" %d", NMEA_Queue[i]);
    printf("\n");
  }
  return 0;
}
