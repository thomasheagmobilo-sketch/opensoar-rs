// karte3: gemeinsamer Kopf (wie k2_common.hpp, ohne LabelBlock/TextInBox). Bindet die ORIGINAL-Quellen direkt ein
// (Renderer, Look, GL-Fassung von Math/Screen.cpp) und die Aufzeichnung (ref/rec). Zeichenbefehle landen als
// Zeilen im Strom rec::Log() ("EMPTY", wenn nichts gezeichnet wurde).
#pragma once
#include <cstdint>
#include <cstring>
#include <cstdio>
#include <cstdlib>
#include <cmath>
#include <string>
#include <sstream>
#include <iostream>
#include <vector>

#include "ui/canvas/Canvas.hpp"
#include "Screen/Layout.hpp"
#include "Math/Angle.hpp"

namespace Layout {
unsigned scale_1024 = 1024, pen_width_scale = 1024, vpt_scale = 1024, text_padding = 2;
// weitere Variablen aus Layout.hpp, die kein Fall liest (nur fuer das Linken)
unsigned scale = 1024, fine_pen_width_scale = 1024, pt_scale = 1024, font_scale = 1024, vdpi = 96;
unsigned minimum_control_height = 0, maximum_control_height = 0, hit_radius = 0, min_screen_pixels = 0;
bool landscape = true;
}

#include "rec/Rec.cpp"
#include "Math/Screen.cpp"       // GL-Fassung (BulkPixelPoint = int16)
#include "ui/canvas/custom/Pen.cpp"

static double h2d(const std::string &s) {
  uint64_t u = std::stoull(s, nullptr, 16);
  double d; std::memcpy(&d, &u, 8); return d;
}
static std::string tk(std::istringstream &in) { std::string s; in >> s; return s; }
static std::string unhex(const std::string &h) {
  std::string o;
  if (h == "-") return o;
  for (size_t i = 0; i + 1 < h.size(); i += 2) o += (char)std::stoi(h.substr(i, 2), nullptr, 16);
  return o;
}
static Color rcol(const std::string &h) {
  unsigned v = (unsigned)std::stoul(h, nullptr, 16);
  return Color(uint8_t(v >> 24), uint8_t(v >> 16), uint8_t(v >> 8), uint8_t(v));
}
static void emit_log() {
  std::string &l = rec::Log();
  std::cout << (l.empty() ? std::string("EMPTY") : l) << "\n";
  l.clear();
}
// nullgefuellte Objekte (DerivedInfo/MoreData/MapSettings haben keinen brauchbaren Standardkonstruktor)
template <class T> static T *mk() {
  void *p = ::operator new(sizeof(T)); std::memset(p, 0, sizeof(T)); return new (p) T();
}
