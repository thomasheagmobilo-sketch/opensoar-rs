// k25-Pruefhilfe
#pragma once
#include "Engine/Task/Ordered/OrderedTask.hpp"
class AbstractTask {};
class TaskManager { public: bool has_task = false; AbstractTask t; OrderedTask ordered;
  const AbstractTask *GetActiveTask() const noexcept { return has_task ? &t : nullptr; }
  const OrderedTask &GetOrderedTask() const noexcept { return ordered; } };
