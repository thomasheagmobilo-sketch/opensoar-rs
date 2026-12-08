// k23-Pruefhilfe
#pragma once
#include "Gauge/ThermalAssistantRenderer.hpp"
#include "Renderer/NextArrowRenderer.hpp"
#include "Look/WindArrowLook.hpp"
struct CirclingPercentLook {};
struct InfoBoxLookStub { bool inverse = false; };
struct K23Dummy {};
struct K23MapLook { K23Dummy task; };
struct Look {
  K23Dummy horizon, trace_history, vario, chart, thermal_band, cross_section;
  K23MapLook map;
  ThermalAssistantGaugeLook thermal_assistant_gauge;
  CirclingPercentLook circling_percent;
  InfoBoxLookStub info_box;
  NextArrowLook next_arrow_info_box;
  WindArrowLook wind_arrow_info_box;
};
