// k23-Pruefhilfe: Leerkoerper, Paint wird nicht geprueft.
#pragma once
#include "NMEA/Attitude.hpp"
#include "NMEA/Derived.hpp"
struct ThermalAssistantGaugeLook {};
class Canvas;
struct PixelRect;
class ThermalAssistantRenderer {
public:
  ThermalAssistantRenderer(const ThermalAssistantGaugeLook &, unsigned, bool) noexcept {}
  void Update(const AttitudeState &, const DerivedInfo &) noexcept {}
  void UpdateLayout(const PixelRect &) noexcept {}
  void Paint(Canvas &) noexcept {}
};
