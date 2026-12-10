// k23-Pruefhilfe
#pragma once
#include "Look/Look.hpp"
#include "NMEA/Derived.hpp"
class Canvas;
struct PixelRect;
class ClimbPercentRenderer {
public:
  explicit ClimbPercentRenderer(const CirclingPercentLook &) noexcept {}
  void Draw(const DerivedInfo &, Canvas &, const PixelRect &, bool) noexcept {}
};
