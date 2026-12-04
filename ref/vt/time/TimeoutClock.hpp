// Prüfstütze w8c: TimeoutClock mit virtueller Uhr (Nanosekunden). Es vergeht nie Zeit, außer der Prüftreiber
// stellt die Uhr vor (w8c_vnow_ns() += ...). Gleiche Rechnung wie time/TimeoutClock.hpp + PeriodClock.hpp
// (last = jetzt + Dauer; Elapsed = jetzt - last, -1 wenn last nicht > 0), nur ohne echte Uhr.
#pragma once
#include <algorithm>
#include <chrono>
#include "time/PeriodClock.hpp"
#include "util/Compiler.h"
extern "C++" { inline long long &w8c_vnow_ns() { static long long t = 1000000000000000LL; return t; } }
class TimeoutClock {
  long long last;
  long long Elapsed() const { return last > 0 ? w8c_vnow_ns() - last : -1; }
public:
  template<class Rep, class Period>
  explicit TimeoutClock(const std::chrono::duration<Rep,Period> &max_duration) noexcept {
    last = w8c_vnow_ns() + std::chrono::duration_cast<std::chrono::steady_clock::duration>(max_duration).count();
  }
  bool HasExpired() const { return Elapsed() > 0; }
  std::chrono::steady_clock::duration GetRemainingSigned() const { return std::chrono::steady_clock::duration(-Elapsed()); }
  std::chrono::steady_clock::duration GetRemainingOrZero() const {
    return std::max(GetRemainingSigned(), std::chrono::steady_clock::duration::zero());
  }
};
