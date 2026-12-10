// k3-Pruefhilfe: DeviceBlackboard-Attrappe fuer Replay/DemoReplayGlue (kein Thread, keine Zusammenfuehrung).
// Basic()/Calculated() gehoeren dem Treiber (nullgefuellt, dann vom Treiber gesetzt).
#pragma once
#include "NMEA/MoreData.hpp"
#include "NMEA/Derived.hpp"
#include <cstring>
#include <mutex>
#include <new>
class DeviceBlackboard {
  template <class T> static T *zeroed() { void *p = ::operator new(sizeof(T)); std::memset(p, 0, sizeof(T)); return new (p) T(); }
  MoreData *basic;
  DerivedInfo *calculated;
  NMEAInfo *replay_data;
public:
  std::mutex mutex;
  unsigned merges = 0, stops = 0;
  DeviceBlackboard() : basic(zeroed<MoreData>()), calculated(zeroed<DerivedInfo>()), replay_data(zeroed<NMEAInfo>()) {}
  const MoreData &Basic() const noexcept { return *basic; }
  MoreData &SetBasic() noexcept { return *basic; }
  const DerivedInfo &Calculated() const noexcept { return *calculated; }
  DerivedInfo &SetCalculated() noexcept { return *calculated; }
  NMEAInfo &SetReplayState() noexcept { return *replay_data; }
  void ScheduleMerge() noexcept { ++merges; }
  void StopReplay() noexcept { ++stops; }
};
