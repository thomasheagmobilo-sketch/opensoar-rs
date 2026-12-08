// k23-Pruefhilfe
#pragma once
#include "Gauge/ThermalAssistantRenderer.hpp"
struct CirclingPercentLook {};
struct InfoBoxLookStub { bool inverse = false; };
struct Look {
  ThermalAssistantGaugeLook thermal_assistant_gauge;
  CirclingPercentLook circling_percent;
  InfoBoxLookStub info_box;
};
