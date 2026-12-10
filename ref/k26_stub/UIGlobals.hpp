#pragma once
#include "MapWindow/GlueMapWindow.hpp"
extern GlueMapWindow k26_map_obj; extern bool k26_map_active;
namespace UIGlobals { inline GlueMapWindow *GetMapIfActive() noexcept { return k26_map_active ? &k26_map_obj : nullptr; } }
