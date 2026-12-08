// k23-Pruefhilfe: CommonInterface mit Blackboard-Daten und Rechen-Einstellungen des Treibers (nur Zugriffe, kein UI).
#pragma once
#include "NMEA/MoreData.hpp"
#include "NMEA/Derived.hpp"
#include "Computer/Settings.hpp"
extern MoreData *k23_basic;
extern DerivedInfo *k23_calculated;
extern ComputerSettings *k23_settings;
namespace CommonInterface {
inline const MoreData &Basic() noexcept { return *k23_basic; }
inline const DerivedInfo &Calculated() noexcept { return *k23_calculated; }
inline const ComputerSettings &GetComputerSettings() noexcept { return *k23_settings; }
inline ComputerSettings &SetComputerSettings() noexcept { return *k23_settings; }
}
