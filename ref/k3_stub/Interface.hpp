// k3-Pruefhilfe: CommonInterface mit genau einer Geraeteeinstellung (devices[0]), die der Treiber setzt.
#pragma once
#include "Device/Config.hpp"
namespace CommonInterface {
struct SystemSettingsStub { DeviceConfig devices[1]; };
inline SystemSettingsStub &GetSystemSettings() noexcept {
  static SystemSettingsStub s = [] { SystemSettingsStub x; x.devices[0].Clear(); return x; }();
  return s;
}
}
