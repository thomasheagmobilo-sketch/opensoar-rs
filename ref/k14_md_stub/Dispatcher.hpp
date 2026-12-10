// SPDX-License-Identifier: GPL-2.0-or-later
// k14: Attrappe für Device/Dispatcher.hpp (LineReceived liegt außerhalb von MultipleDevices); Exclude() macht den übergebenen Index sichtbar.
#pragma once
class MultipleDevices;
class DeviceDispatcher {
  MultipleDevices &devices; unsigned exclude;
public:
  DeviceDispatcher(MultipleDevices &d, unsigned e) noexcept : devices(d), exclude(e) {}
  unsigned Exclude() const noexcept { return exclude; }
};
