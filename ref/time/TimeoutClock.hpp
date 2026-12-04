// Pruefhilfe (w8b): TimeoutClock mit EINGEFRORENER Uhr, wie die Rust-Seite (device_drivers::port::TimeoutClock).
// Es vergeht nie Zeit; Zeitablauf kommt nur aus den Timeouts des geskripteten Ports. Gleiche Schnittstelle wie das Original.
#pragma once
#include "time/PeriodClock.hpp"
#include "util/Compiler.h"
#include <algorithm>
#include <chrono>
class TimeoutClock {
  std::chrono::steady_clock::duration remaining;
public:
  template<class Rep, class Period>
  explicit TimeoutClock(const std::chrono::duration<Rep,Period> &max_duration) noexcept
    :remaining(std::chrono::duration_cast<std::chrono::steady_clock::duration>(max_duration)) {}
  bool HasExpired() const { return -remaining > std::chrono::steady_clock::duration::zero(); }
  std::chrono::steady_clock::duration GetRemainingSigned() const { return remaining; }
  std::chrono::steady_clock::duration GetRemainingOrZero() const {
    return std::max(GetRemainingSigned(), std::chrono::steady_clock::duration::zero());
  }
};
