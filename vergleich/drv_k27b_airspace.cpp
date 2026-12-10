// Referenz-Treiber k27b_airspace: ORIGINAL Input/InputEventsAirspace.cpp, Aussenwelt aus ref/k27b_stub (Aufzeichnung).
#include "k27b_welt.hpp"
#include "Input/InputEventsAirspace.cpp"
#include "k27b_common.hpp"

int main() {
  static const K27bEreignis ev[] = {
    {"eventAirSpace", &InputEvents::eventAirSpace},
    {"eventClearAirspaceWarnings", &InputEvents::eventClearAirspaceWarnings},
    {"eventNearestAirspaceDetails", &InputEvents::eventNearestAirspaceDetails},
  };
  return k27b_lauf(ev, sizeof(ev) / sizeof(*ev));
}
