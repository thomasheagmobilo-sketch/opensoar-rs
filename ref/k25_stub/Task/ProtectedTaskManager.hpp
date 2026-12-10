// k25-Pruefhilfe: Lease ohne Sperre
#pragma once
#include "Engine/Task/TaskManager.hpp"
class ProtectedTaskManager { public: TaskManager tm;
  class Lease { TaskManager &m; public: explicit Lease(ProtectedTaskManager &p) noexcept : m(p.tm) {} TaskManager *operator->() noexcept { return &m; } }; };
