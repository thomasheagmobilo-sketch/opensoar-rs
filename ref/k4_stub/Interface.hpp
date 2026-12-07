// Pruefstuetze k4 (nicht aus OpenSoar): Interface.hpp zieht die ganze Oberflaeche (Blackboard, Main-Thread-Pruefung).
// Logger/LoggerImpl.cpp braucht daraus nur CommonInterface::GetSystemSettings().devices[0] (GetGPSDeviceName).
// Der Treiber setzt devices[0] selbst.
#pragma once
#include "Device/Config.hpp"
struct SystemSettings { DeviceConfig devices[1]; };
namespace CommonInterface {
extern SystemSettings k4_system_settings;
static inline const SystemSettings &GetSystemSettings() noexcept { return k4_system_settings; }
}
