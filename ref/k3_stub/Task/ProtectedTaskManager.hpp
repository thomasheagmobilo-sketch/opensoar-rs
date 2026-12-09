// k3-Pruefhilfe: ProtectedTaskManager ohne Sperre; ExclusiveLease liefert den TaskManager.
#pragma once
#include "Engine/Task/TaskManager.hpp"
class ProtectedTaskManager {
public:
  TaskManager &tm;
  explicit ProtectedTaskManager(TaskManager &_tm) noexcept : tm(_tm) {}
  class ExclusiveLease {
    TaskManager &t;
  public:
    explicit ExclusiveLease(ProtectedTaskManager &p) noexcept : t(p.tm) {}
    operator TaskManager &() noexcept { return t; }
    TaskManager &operator*() noexcept { return t; }
    TaskManager *operator->() noexcept { return &t; }
  };
};
