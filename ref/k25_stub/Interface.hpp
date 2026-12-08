// k25-Pruefhilfe: CommonInterface mit Blackboard-, Einstellungs- und UI-Zustand des Treibers.
#pragma once
#include "NMEA/MoreData.hpp"
#include "NMEA/Derived.hpp"
#include "Computer/Settings.hpp"
#include "MapSettings.hpp"
#include "UISettings.hpp"
#include "UIState.hpp"
#include "MainWindow.hpp"
extern MoreData *k25_basic;
extern DerivedInfo *k25_calculated;
extern ComputerSettings *k25_settings;
extern MapSettings *k25_map;
extern UISettings *k25_ui;
extern UIState *k25_uistate;
extern bool k25_movement;
namespace CommonInterface {
inline MainWindow *main_window = nullptr;
inline const MoreData &Basic() noexcept { return *k25_basic; }
inline const DerivedInfo &Calculated() noexcept { return *k25_calculated; }
inline const ComputerSettings &GetComputerSettings() noexcept { return *k25_settings; }
inline const MapSettings &GetMapSettings() noexcept { return *k25_map; }
inline const UISettings &GetUISettings() noexcept { return *k25_ui; }
inline UISettings &SetUISettings() noexcept { return *k25_ui; }
inline const UIState &GetUIState() noexcept { return *k25_uistate; }
inline bool MovementDetected() noexcept { return k25_movement; }
}
