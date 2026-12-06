// karte3: Stummel fuer Look/MapLook.hpp: nur das, was TrackLineRenderer liest (track_line_pen).
// Die uebrige Look-Kette (MapLook::Initialise: Schriften, Bitmaps, Dutzende Stifte) ist nicht Teil der Welle.
// Die Zeile ist wortgleich aus Look/MapLook.cpp (Zeile 56): track_line_pen.Create(3, COLOR_GRAY);
#pragma once
#include "ui/canvas/Canvas.hpp"

struct MapLook {
  Pen track_line_pen;

  void Initialise() { track_line_pen.Create(3, COLOR_GRAY); }
};
