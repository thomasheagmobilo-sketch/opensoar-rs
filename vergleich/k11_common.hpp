// Gemeinsamer Kopf der k11-Treiber (BasicComputer/ConditionMonitor/Stats/Log/Warning): ORIGINAL-Quellen direkt eingebunden,
// Message/InputEvents/Logger sind Attrappen, die Aufrufe als Zahlencodes aufzeichnen (Spiegel: computer/src/events.rs).
#pragma once
#include "k1_common.hpp"
#include <vector>

static std::vector<long long> k11_events;
void k11_event(long long code) { k11_events.push_back(code); }

namespace Message {
void K11AddMessage(const char *text, const char *) noexcept {
  if (!std::strcmp(text, "Expect early task arrival")) k11_event(1);
  else if (!std::strcmp(text, "Expect arrival past sunset")) k11_event(2);
  else if (!std::strcmp(text, "Significant wind change")) k11_event(3);
  else k11_event(99);
}
}
#include "Input/InputQueue.hpp"
namespace InputEvents {
bool processGlideComputer(unsigned id) {
  switch (id) {
  case GCE_FLIGHTMODE_FINALGLIDE_ABOVE: k11_event(10); break;
  case GCE_FLIGHTMODE_FINALGLIDE_BELOW: k11_event(11); break;
  case GCE_FLIGHTMODE_FINALGLIDE_TERRAIN: k11_event(12); break;
  case GCE_LANDABLE_UNREACHABLE: k11_event(13); break;
  case GCE_AIRSPACE_NEAR: k11_event(14); break;
  case GCE_AIRSPACE_ENTER: k11_event(15); break;
  default: k11_event(98);
  }
  return true;
}
}

static void k11_flush(std::string &o) {
  k1_i(o, (long long)k11_events.size());
  for (auto c : k11_events) k1_i(o, c);
  k11_events.clear();
}
template <class T> static T *mk() {
  void *p = ::operator new(sizeof(T)); std::memset(p, 0, sizeof(T)); return new (p) T();
}
static std::vector<std::string> k11_tok;
