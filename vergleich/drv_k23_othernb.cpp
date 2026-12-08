// Referenz-Treiber (Welle k23b, Modul k23_othernb): wie k23_other, aber ohne HAVE_BATTERY.
#define K23_NOBAT
// Android-Bau (-DANDROID setzt sonst HAVE_BATTERY): Original-Kopf einmal ohne ANDROID einlesen, #pragma once haelt ihn so
#pragma push_macro("ANDROID")
#undef ANDROID
#include "Hardware/PowerFeatures.hpp"
#pragma pop_macro("ANDROID")
#include "drv_k23_other.cpp"
