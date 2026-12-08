// k23-Pruefhilfe: CommonInterface mit Blackboard-Daten und Rechen-Einstellungen des Treibers (nur Zugriffe, kein UI).
#pragma once
#include "NMEA/MoreData.hpp"
#include "NMEA/Derived.hpp"
#include "Computer/Settings.hpp"
#include "MapSettings.hpp"
#include "PageSettings.hpp"
#include "PageState.hpp"
extern MoreData *k23_basic;
extern DerivedInfo *k23_calculated;
extern ComputerSettings *k23_settings;
extern MapSettings *k23_map;
struct K23UISettings { PageSettings pages; };
struct K23UIState { PagesState pages; };
extern K23UISettings *k23_ui_settings;
extern K23UIState *k23_ui_state;
namespace CommonInterface {
inline const MoreData &Basic() noexcept { return *k23_basic; }
inline const DerivedInfo &Calculated() noexcept { return *k23_calculated; }
inline const ComputerSettings &GetComputerSettings() noexcept { return *k23_settings; }
inline const MapSettings &GetMapSettings() noexcept { return *k23_map; }
inline ComputerSettings &SetComputerSettings() noexcept { return *k23_settings; }
inline const K23UISettings &GetUISettings() noexcept { return *k23_ui_settings; }
inline const K23UIState &GetUIState() noexcept { return *k23_ui_state; }
inline int Full() noexcept { return 0; }
}
