// k23-Pruefhilfe: nur die Zeiger, die die InfoBox-Quellen lesen.
#pragma once
#include "Blackboard/DeviceBlackboard.hpp"
class ProtectedTaskManager;
struct K23Nothing;
// Zeiger mit get(), wie ihn die Originalquellen am std::unique_ptr benutzen
struct K23TaskManagerPtr {
  ProtectedTaskManager *p = nullptr;
  K23TaskManagerPtr &operator=(ProtectedTaskManager *q) noexcept { p = q; return *this; }
  ProtectedTaskManager *get() const noexcept { return p; }
  ProtectedTaskManager *operator->() const noexcept { return p; }
  ProtectedTaskManager &operator*() const noexcept { return *p; }
  explicit operator bool() const noexcept { return p != nullptr; }
};
struct BackendComponents {
  DeviceBlackboard *device_blackboard = nullptr;
  K23TaskManagerPtr protected_task_manager;
  K23Nothing *glide_computer = nullptr;
};
extern BackendComponents *backend_components;
