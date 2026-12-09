// Referenz-Treiber k27b_settings: ORIGINAL Input/InputEventsSettings.cpp, Aussenwelt aus ref/k27b_stub (Aufzeichnung).
#include "k27b_welt.hpp"
#include "Input/InputEventsSettings.cpp"
#include "k27b_common.hpp"

int main() {
  static const K27bEreignis ev[] = {
    {"eventSounds", &InputEvents::eventSounds},
    {"eventSnailTrail", &InputEvents::eventSnailTrail},
    {"eventTerrainTopology", &InputEvents::eventTerrainTopology},
    {"eventTerrainTopography", &InputEvents::eventTerrainTopography},
    {"eventAudioDeadband", &InputEvents::eventAudioDeadband},
    {"eventBugs", &InputEvents::eventBugs},
    {"eventBallast", &InputEvents::eventBallast},
    {"eventProfileLoad", &InputEvents::eventProfileLoad},
    {"eventProfileSave", &InputEvents::eventProfileSave},
    {"eventAdjustForecastTemperature", &InputEvents::eventAdjustForecastTemperature},
    {"eventDeclutterLabels", &InputEvents::eventDeclutterLabels},
    {"eventAirspaceDisplayMode", &InputEvents::eventAirspaceDisplayMode},
    {"eventOrientationCruise", &InputEvents::eventOrientationCruise},
    {"eventOrientationCircling", &InputEvents::eventOrientationCircling},
  };
  return k27b_lauf(ev, sizeof(ev) / sizeof(*ev));
}
