// Gemeinsamer Teil der k23-Content-Treiber (C++-Referenz). Zeile = 11 Einheiten, Funktionsname, dann Paare "<schluessel> <hexwert>".
// Werte: Doubles als 16-stelliges Hex der Bits, Ganzzahlen/Wahrheitswerte als Hex. Ausgabe: Titel Wert Kommentar (Hex) Einheit Farben custom.
// Der Treiber definiert vor dem Einbinden von k23_main.hpp: bool k23_apply(const std::string &key, uint64_t v) und bool k23_run(const std::string &fn, InfoBoxData &d).
#pragma once
#include "InfoBoxes/Data.cpp"
#include "InfoBoxes/Format.cpp"
#include "InfoBoxes/Units.cpp"
#include "Formatter/AngleFormatter.cpp"
#include "Formatter/GlideRatioFormatter.cpp"
#include "Formatter/TimeFormatter.cpp"
#include "Units/Units.hpp"
#include "Units/UnitsStore.hpp"
#include "Interface.hpp"
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <cstdlib>
#include <iostream>
#include <sstream>
#include <string>
MoreData *k23_basic;
DerivedInfo *k23_calculated;
ComputerSettings *k23_settings;
MapSettings *k23_map;
std::time_t k23_now;
static inline double K23D(uint64_t u) { double d; std::memcpy(&d, &u, 8); return d; }
static inline void K23V(Validity &v, uint64_t on) { v.last = decltype(v.last)(on ? 1 : 0); }
template <class T> static T *k23_zeroed() { void *p = ::operator new(sizeof(T)); std::memset(p, 0, sizeof(T)); return new (p) T(); }
static void K23HX(const char *s) { if (!*s) { std::printf("-"); return; } for (const unsigned char *p = (const unsigned char *)s; *p; ++p) std::printf("%02x", *p); }
