// Referenz-Treiber k27b_task: ORIGINAL Input/InputEventsTask.cpp, Aussenwelt aus ref/k27b_stub (Aufzeichnung).
#include "k27b_welt.hpp"
#include "Input/InputEventsTask.cpp"
#include "k27b_common.hpp"

int main() {
  static const K27bEreignis ev[] = {
    {"eventArmAdvance", &InputEvents::eventArmAdvance},
    {"eventCalculator", &InputEvents::eventCalculator},
    {"eventGotoLookup", &InputEvents::eventGotoLookup},
    {"eventMacCready", &InputEvents::eventMacCready},
    {"eventAdjustWaypoint", &InputEvents::eventAdjustWaypoint},
    {"eventAbortTask", &InputEvents::eventAbortTask},
    {"eventTaskLoad", &InputEvents::eventTaskLoad},
    {"eventTaskSave", &InputEvents::eventTaskSave},
    {"eventTaskTransition", &InputEvents::eventTaskTransition},
    {"eventResetTask", &InputEvents::eventResetTask},
  };
  return k27b_lauf(ev, sizeof(ev) / sizeof(*ev));
}
