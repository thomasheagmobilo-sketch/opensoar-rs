#pragma once
#include "k26_log.hpp"
namespace ActionInterface {
inline void UpdateDisplayMode() { k26_note("UpdateDisplayMode"); }
inline void SendUIState() { k26_note("SendUIState"); }
}
