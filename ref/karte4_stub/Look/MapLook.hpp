// karte4: Stummel fuer Look/MapLook.hpp: nur der Kompass-Teil (CompassRenderer liest compass_pen/-brush und
// compass_triangle_pen/-brush) plus track_line_pen (wie ref/rec). Die Zeilen in Initialise() sind wortgleich aus
// Look/MapLook.cpp (Zeilen 15 und 35-42); die uebrige Look-Kette ist nicht Teil der Welle.
#pragma once
#include "ui/canvas/Canvas.hpp"
#include "Screen/Layout.hpp"
#include "Look/Colors.hpp"
#include "Asset.hpp"

struct MapLook {
  Pen track_line_pen;
  Pen compass_pen;
  Pen compass_triangle_pen;
  Brush compass_brush;
  Brush compass_triangle_brush;

  void Initialise() {
    track_line_pen.Create(3, COLOR_GRAY);
    const uint8_t alpha = ALPHA_OVERLAY;
    compass_brush.Create(IsDithered() ? COLOR_WHITE : ColorWithAlpha(Color(207, 207, 207), alpha));
    compass_pen.Create(Layout::ScalePenWidth(1),
                       HasColors()? COLOR_GRAY : COLOR_BLACK);
    compass_triangle_brush.Create(IsDithered()
                                  ? COLOR_BLACK
                                  : ColorWithAlpha(Color(50, 50, 50), alpha));
    compass_triangle_pen.Create(Layout::ScalePenWidth(1),
                                HasColors() ? COLOR_GRAY : COLOR_BLACK);
  }
};
