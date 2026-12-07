// k3-Pruefhilfe: UI::Timer ohne Ereignisschleife; merkt sich nur den letzten Zeitplan (ns, -1 = Cancel, -2 = keiner).
#pragma once
#include <chrono>
#include <cstdint>
#include <functional>
extern std::int64_t k3_sched_ns;
namespace UI {
class Timer {
  std::function<void()> callback;
public:
  explicit Timer(std::function<void()> _callback) noexcept : callback(std::move(_callback)) {}
  void Schedule(std::chrono::steady_clock::duration d) noexcept { k3_sched_ns = d.count(); }
  void Cancel() noexcept { k3_sched_ns = -1; }
};
}
