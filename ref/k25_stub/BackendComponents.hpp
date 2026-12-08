// k25-Pruefhilfe
#pragma once
#include "Task/ProtectedTaskManager.hpp"
#include "Device/MultipleDevices.hpp"
#include "Logger/Logger.hpp"
struct BackendComponents { ProtectedTaskManager *protected_task_manager = nullptr; MultipleDevices *devices = nullptr; Logger *igc_logger = nullptr; };
extern BackendComponents *backend_components;
