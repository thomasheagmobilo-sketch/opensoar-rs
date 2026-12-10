// k9-Pruefhilfe: UI::Timer ohne Ereignisschleife. Alle Timer stehen in einem Register; der Treiber loest faellige Timer aus
// (Operation "adv"). Schedule ueberschreibt den Zeitplan, Cancel loescht ihn.
#pragma once
#include <algorithm>
#include <chrono>
#include <cstdint>
#include <functional>
#include <vector>
extern std::int64_t k9_fake_now_ns;
namespace UI {
class Timer;
}
extern std::vector<UI::Timer *> k9_timers;
namespace UI {
class Timer {
  std::function<void()> callback;
public:
  bool pending = false;
  std::int64_t due_ns = 0;
  explicit Timer(std::function<void()> _callback) noexcept : callback(std::move(_callback)) { k9_timers.push_back(this); }
  Timer(const Timer &) = delete;
  ~Timer() noexcept { k9_timers.erase(std::remove(k9_timers.begin(), k9_timers.end(), this), k9_timers.end()); }
  bool IsPending() const noexcept { return pending; }
  void Schedule(std::chrono::steady_clock::duration d) noexcept { pending = true; due_ns = k9_fake_now_ns + d.count(); }
  void Cancel() noexcept { pending = false; }
  void Fire() { pending = false; callback(); }
};
}
