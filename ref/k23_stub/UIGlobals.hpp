// k23-Pruefhilfe
#pragma once
#include "Look/Look.hpp"
namespace UIGlobals { inline const Look &GetLook() noexcept { static Look l; return l; } inline int GetMainWindow() noexcept { return 0; } }
