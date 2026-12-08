// k23-Pruefhilfe: nur die Zeiger, die die InfoBox-Quellen lesen.
#pragma once
#include "Blackboard/DeviceBlackboard.hpp"
struct BackendComponents {
  DeviceBlackboard *device_blackboard = nullptr;
};
extern BackendComponents *backend_components;
