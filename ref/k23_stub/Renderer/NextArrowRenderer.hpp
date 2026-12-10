// k23-Pruefhilfe: Zeichnen nicht geprueft
#pragma once
class Canvas;
class Angle;
struct NextArrowLook {};
struct PixelRect;
class NextArrowRenderer {
public:
  NextArrowRenderer(const NextArrowLook &) {}
  void DrawArrow(Canvas &, const PixelRect &, Angle) {}
};
