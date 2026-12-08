// k23-Pruefhilfe: nur die Setzer, die HandleKey der InfoBoxen aufruft (werden nicht ausgefuehrt).
#pragma once
#include "Math/Angle.hpp"
struct DeviceBlackboard {
  void SetSpeed(double) noexcept {}
  void SetTrack(Angle) noexcept {}
};
