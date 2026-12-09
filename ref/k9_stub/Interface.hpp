// k9-Pruefhilfe: CommonInterface mit Blackboard-Daten, Rechen-/UI-Einstellungen und Listener-Verwaltung des Treibers.
#pragma once
#include "NMEA/MoreData.hpp"
#include "NMEA/Derived.hpp"
#include "Computer/Wind/Settings.hpp"
#include "Blackboard/BlackboardListener.hpp"
struct K9ComputerSettings { WindSettings wind; };
struct K9UISettings { bool enable_airspace_warning_dialog; };
struct K9LiveBlackboard {
  BlackboardListener *listener = nullptr;
  void AddListener(BlackboardListener &l) noexcept { listener = &l; }
  void RemoveListener(BlackboardListener &) noexcept { listener = nullptr; }
};
extern MoreData *k9_basic;
extern DerivedInfo *k9_calculated;
extern K9ComputerSettings *k9_settings;
extern K9UISettings *k9_ui;
extern K9LiveBlackboard *k9_live;
namespace CommonInterface {
inline const MoreData &Basic() noexcept { return *k9_basic; }
inline const DerivedInfo &Calculated() noexcept { return *k9_calculated; }
inline K9ComputerSettings &SetComputerSettings() noexcept { return *k9_settings; }
inline const K9UISettings &GetUISettings() noexcept { return *k9_ui; }
inline K9LiveBlackboard &GetLiveBlackboard() noexcept { return *k9_live; }
}
