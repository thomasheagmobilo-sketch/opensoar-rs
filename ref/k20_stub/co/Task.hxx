// Prüfstub (k20): Co::Task ohne Coroutinen. co_await/co_return werden im Treiber auf return/await_tag* abgebildet.
#pragma once
namespace Co {
template<typename T> class Task {
  T v;
public:
  Task(T x) : v(static_cast<T &&>(x)) {}
  T take() { return static_cast<T &&>(v); }
};
struct AwaitTag {};
template<typename T> T operator*(AwaitTag, Task<T> &&t) { return t.take(); }
}
