// k9-Pruefhilfe: ProtectedTaskManager ohne Sperre (ExclusiveLease/Lease liefern den TaskManager).
#pragma once
#include "Engine/Task/TaskManager.hpp"
#include "Engine/Task/Ordered/Settings.hpp"
class ProtectedTaskManager {
public:
  TaskManager &tm;
  explicit ProtectedTaskManager(TaskManager &_tm) noexcept : tm(_tm) {}
  const OrderedTaskSettings GetOrderedTaskSettings() const noexcept { return tm.GetOrderedTask().GetOrderedTaskSettings(); }
  class ExclusiveLease {
    TaskManager &t;
  public:
    explicit ExclusiveLease(ProtectedTaskManager &p) noexcept : t(p.tm) {}
    TaskManager &operator*() noexcept { return t; }
    TaskManager *operator->() noexcept { return &t; }
  };
  class Lease {
    const TaskManager &t;
  public:
    explicit Lease(const ProtectedTaskManager &p) noexcept : t(p.tm) {}
    const TaskManager &operator*() const noexcept { return t; }
    const TaskManager *operator->() const noexcept { return &t; }
  };
};
