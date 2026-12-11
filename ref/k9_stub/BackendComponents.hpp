// k9-Pruefhilfe: nur die Zeiger, die die Monitore lesen.
#pragma once
#include "Task/ProtectedTaskManager.hpp"
#include "Airspace/ProtectedAirspaceWarningManager.hpp"
struct BackendComponents {
  ProtectedTaskManager *protected_task_manager = nullptr;
  ProtectedAirspaceWarningManager *airspace_warnings = nullptr;
  ProtectedAirspaceWarningManager *GetAirspaceWarnings() const noexcept { return airspace_warnings; }
};
extern BackendComponents *backend_components;
