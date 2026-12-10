// k22-Attrappe fuer thread/Cond.hxx: Einthread-Pruefung von BufferedPort.  wait_for() simuliert "niemand meldet sich":
// die virtuelle Uhr (ref/vt/time/TimeoutClock.hpp) laeuft um die volle Wartezeit weiter, danach kehrt der Aufruf zurueck.
#pragma once
#include <chrono>
#include <mutex>
#include "time/TimeoutClock.hpp"
class Cond {
public:
  void notify_one() noexcept {}
  void notify_all() noexcept {}
  template<class L, class Rep, class Period>
  bool wait_for(L &, const std::chrono::duration<Rep, Period> &d) noexcept {
    w8c_vnow_ns() += std::chrono::duration_cast<std::chrono::nanoseconds>(d).count();
    return false;
  }
};
