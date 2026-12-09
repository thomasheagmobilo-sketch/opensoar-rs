// Referenz-Treiber (Welle k23b, Modul k23_othernb): wie k23_other, aber ohne HAVE_BATTERY.
#define K23_NOBAT
// Android-Bau (-DANDROID setzt sonst HAVE_BATTERY): Original-Kopf einmal ohne ANDROID einlesen, #pragma once haelt ihn so
#define PN_ANDROID_AUS
#include "plattform_nachstellen.h"
#include "Hardware/PowerFeatures.hpp"
#define PN_ANDROID_ZURUECK
#include "plattform_nachstellen.h"
#include "drv_k23_other.cpp"
