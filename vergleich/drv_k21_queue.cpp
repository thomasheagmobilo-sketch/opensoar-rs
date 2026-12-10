// Referenz-Treiber k21_queue: ORIGINAL Input/InputQueue.cpp (Warteschlangen fuer Glide-Computer- und NMEA-Ereignisse).
// Befehle: clr | nmea <n> | gce <n> | do. Ausgabe je Zeile: Aufrufe der _real-Funktionen ("g<n>"/"n<n>" der Reihe nach) und beide Schlangen.
#include <string>
#include <string_view>
#include <mutex>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <iostream>
#include <vector>
#include "Input/InputEvents.hpp"

using namespace std;
static string g_calls;
bool InMainThread() { return true; }
bool InputEvents::processNmea_real(unsigned key) noexcept { g_calls += " n" + to_string((int)key); return true; }
bool InputEvents::processGlideComputer_real(unsigned id) noexcept { g_calls += " g" + to_string((int)id); return true; }
#include "Input/InputQueue.cpp"

int main() {
  string line;
  void (*volatile do_fn)() = &InputEvents::DoQueuedEvents;
  bool (*volatile nmea_fn)(unsigned) = &InputEvents::processNmea;
  bool (*volatile gce_fn)(unsigned) = &InputEvents::processGlideComputer;
  void (*volatile clr_fn)() = &InputEvents::ClearQueues;
  while (getline(cin, line)) {
    size_t sp = line.find(' ');
    string op = line.substr(0, sp);
    unsigned n = sp == string::npos ? 0 : (unsigned)strtoul(line.c_str() + sp + 1, nullptr, 10);
    g_calls.clear();
    if (op == "clr") clr_fn();
    else if (op == "nmea") nmea_fn(n);
    else if (op == "gce") gce_fn(n);
    else if (op == "do") do_fn();
    printf("Q%s |", g_calls.c_str());
    for (unsigned i = 0; i < MAX_GCE_QUEUE; i++) printf(" %d", GCE_Queue[i]);
    printf(" |");
    for (unsigned i = 0; i < MAX_NMEA_QUEUE; i++) printf(" %d", NMEA_Queue[i]);
    printf("\n");
  }
  return 0;
}
