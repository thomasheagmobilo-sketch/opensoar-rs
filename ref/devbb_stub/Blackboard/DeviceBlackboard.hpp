// SPDX-License-Identifier: GPL-2.0-or-later
// Pruefstuetze k2e (nicht aus OpenSoar): ersetzt Blackboard/DeviceBlackboard.hpp nur beim Bau von
// Waypoint/HomeGlue.cpp und im Treiber. Zeichnet SetStartupLocation auf (die echte Klasse haengt an der ganzen Geraete-Kette).
#pragma once
#include "Geo/GeoPoint.hpp"
#include "Computer/Settings.hpp"
#include "TeamCode/Settings.hpp"
#include <cstdint>
inline int k2e_start_calls = 0;
inline GeoPoint k2e_start_loc;
inline double k2e_start_alt = 0;
class DeviceBlackboard {
public:
  void SetStartupLocation(const GeoPoint &loc, double alt) noexcept {
    ++k2e_start_calls; k2e_start_loc = loc; k2e_start_alt = alt;
  }
};
