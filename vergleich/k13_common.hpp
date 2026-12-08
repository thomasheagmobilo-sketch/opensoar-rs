// Gemeinsamer Kopf der k11-Treiber (BasicComputer/ConditionMonitor/Stats/Log/Warning): ORIGINAL-Quellen direkt eingebunden,
// Message/InputEvents/Logger sind Attrappen, die Aufrufe als Zahlencodes aufzeichnen (Spiegel: computer/src/events.rs; k13: vollstaendige GCE-Tabelle).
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
  case GCE_ARM_READY: k11_event(16); break;
  case GCE_TASK_NEXTWAYPOINT: k11_event(17); break;
  case GCE_TASK_START: k11_event(18); break;
  case GCE_TASK_FINISH: k11_event(19); break;
  case GCE_TAKEOFF: k11_event(30); break;
  case GCE_LANDING: k11_event(31); break;
  case GCE_FLIGHTMODE_CLIMB: k11_event(32); break;
  case GCE_FLIGHTMODE_CRUISE: k11_event(33); break;
  case GCE_FLIGHTMODE_FINALGLIDE: k11_event(34); break;
  case GCE_FLARM_TRAFFIC: k11_event(35); break;
  case GCE_FLARM_NOTRAFFIC: k11_event(36); break;
  case GCE_FLARM_NEWTRAFFIC: k11_event(37); break;
  case GCE_TEAM_POS_REACHED: k11_event(38); break;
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
