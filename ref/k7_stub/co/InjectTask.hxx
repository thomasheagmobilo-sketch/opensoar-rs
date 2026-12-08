// Ersatz fuer co/InjectTask.hxx (k7): die Koroutine laeuft synchron in Start(); "laeuft noch"
// (operator bool) wird vom Pruefer ueber k7_task_busy gesetzt, Cancel() loescht es (wie alive=false).
#pragma once
#include "co/InvokeTask.hxx"
#include "event/SocketEvent.hxx"
#include "util/BindMethod.hxx"
inline bool k7_task_busy = false;
namespace Co {
class InjectTask {
  using Callback = InvokeTask::Callback;
  InvokeTask task;
  Callback callback;
public:
  explicit InjectTask(EventLoop &) noexcept {}
  operator bool() const noexcept { return k7_task_busy; }
  void Start(InvokeTask _task, Callback _callback) noexcept {
    task = std::move(_task);
    callback = _callback;
    task.Start(BIND_THIS_METHOD(OnCompletion));
  }
  void Cancel() noexcept { k7_task_busy = false; }
private:
  void OnCompletion(std::exception_ptr error) noexcept { callback(std::move(error)); }
};
}
