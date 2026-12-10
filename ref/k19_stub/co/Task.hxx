// Pruefstuetze (nicht aus OpenSoar): Co::Task als eifrige Koroutine ohne Ereignisschleife. Alle Stuetzen
// laufen sofort durch; das Ergebnis oder die Ausnahme wartet im Versprechen.
#pragma once
#include <coroutine>
#include <exception>
#include <optional>
#include <utility>

namespace Co {

template<typename T>
class Task {
public:
  struct promise_type {
    std::optional<T> value;
    std::exception_ptr ex;
    Task get_return_object() { return Task{std::coroutine_handle<promise_type>::from_promise(*this)}; }
    std::suspend_never initial_suspend() noexcept { return {}; }
    std::suspend_always final_suspend() noexcept { return {}; }
    template<typename U> void return_value(U &&u) { value.emplace(std::forward<U>(u)); }
    void unhandled_exception() noexcept { ex = std::current_exception(); }
  };

  explicit Task(std::coroutine_handle<promise_type> _h) noexcept : h(_h) {}
  Task(Task &&o) noexcept : h(std::exchange(o.h, nullptr)) {}
  Task(const Task &) = delete;
  ~Task() { if (h) h.destroy(); }

  bool await_ready() const noexcept { return true; }
  void await_suspend(std::coroutine_handle<>) const noexcept {}
  T await_resume() {
    if (h.promise().ex) std::rethrow_exception(h.promise().ex);
    return std::move(*h.promise().value);
  }
  T Get() { return await_resume(); }

private:
  std::coroutine_handle<promise_type> h;
};

} // namespace Co
